//! The stuff smoke and clouds are made of in a look that asks for it (common.glsl, u_billow): a cube of noise that repeats without a seam, in four
//! channels. Its heads are round and its creases sharp, which value noise (u_noise) has not in it however it is summed.
//!
//! Red is the shape of a cloud as a whole, soft masses with round heads ("Perlin-Worley": A. Schneider, "The Real-time Volumetric Cloudscapes of
//! Horizon: Zero Dawn", 2015); green heads on heads, large to small; blue the same twice as fine; alpha soft noise, for pushing the others about.

use rayon::prelude::*;

use crate::rng::Pcg64;

/// Voxels a side.
pub const SIDE: usize = 128;

type V3 = [f32; 3];

/// A lattice of `n` cells a side with something in each: a point in its cell, or a slope.
struct Lattice {
    n: usize,
    held: Vec<V3>,
}

impl Lattice {
    fn new(rng: &mut Pcg64, n: usize) -> Lattice {
        let held = rng
            .bytes_u8(n * n * n * 6)
            .chunks_exact(6)
            .map(|v| std::array::from_fn(|k| f32::from(u16::from_le_bytes([v[2 * k], v[2 * k + 1]])) / 65536.0))
            .collect();
        Lattice { n, held }
    }

    fn at(&self, x: i32, y: i32, z: i32) -> V3 {
        let n = self.n as i32;
        let k = |v: i32| v.rem_euclid(n) as usize;
        self.held[(k(z) * self.n + k(y)) * self.n + k(x)]
    }

    /// 1 on a point, 0 a cell away from the nearest: round heads. p: 0..1 over the cube.
    fn heads(&self, p: V3) -> f32 {
        let q = p.map(|v| v * self.n as f32);
        let i = q.map(|v| v.floor() as i32);
        let mut near = 9.0f32;
        for z in -1..=1 {
            for y in -1..=1 {
                for x in -1..=1 {
                    let c = [i[0] + x, i[1] + y, i[2] + z];
                    let h = self.at(c[0], c[1], c[2]);
                    near = near.min((0..3).map(|k| (c[k] as f32 + h[k] - q[k]).powi(2)).sum());
                }
            }
        }
        (1.0 - near.sqrt()).max(0.0)
    }

    /// Soft noise, 0..1, a half at the lattice's points.
    fn soft(&self, p: V3) -> f32 {
        let q = p.map(|v| v * self.n as f32);
        let i = q.map(|v| v.floor() as i32);
        let f: V3 = std::array::from_fn(|k| q[k] - i[k] as f32);
        let u = f.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
        let mut sum = 0.0;
        for c in 0..8 {
            let o = [c & 1, c >> 1 & 1, c >> 2];
            let g = self.at(i[0] + o[0], i[1] + o[1], i[2] + o[2]);
            let slope: f32 = (0..3).map(|k| (2.0 * g[k] - 1.0) * (f[k] - o[k] as f32)).sum();
            sum += slope * (0..3).map(|k| if o[k] == 1 { u[k] } else { 1.0 - u[k] }).product::<f32>();
        }
        (0.5 + 0.85 * sum).clamp(0.0, 1.0)
    }
}

/// `SIDE`^3 RGBA pixels, the same on every machine.
pub fn texture() -> Vec<u8> {
    let mut rng = Pcg64::new(23);
    let heads = [5, 10, 20, 40].map(|n| Lattice::new(&mut rng, n));
    let soft = [4, 8, 16, 32].map(|n| Lattice::new(&mut rng, n));
    let mut out = vec![0u8; SIDE * SIDE * SIDE * 4];
    out.par_chunks_exact_mut(SIDE * SIDE * 4).enumerate().for_each(|(z, slice)| {
        for (k, pixel) in slice.chunks_exact_mut(4).enumerate() {
            let p = [k % SIDE, k / SIDE, z].map(|v| (v as f32 + 0.5) / SIDE as f32);
            let h = [0, 1, 2, 3].map(|i| heads[i].heads(p));
            let s = [0, 1, 2, 3].map(|i| soft[i].soft(p));
            let large = 0.625 * h[0] + 0.25 * h[1] + 0.125 * h[2];
            let small = 0.625 * h[1] + 0.25 * h[2] + 0.125 * h[3];
            let mass = 0.53 * s[0] + 0.27 * s[1] + 0.13 * s[2] + 0.07 * s[3];
            let whole = (mass + large - 0.30) / (0.70 + large);
            for (c, v) in [whole, large, small, mass].into_iter().enumerate() {
                pixel[c] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It repeats without a seam, uses its range, and its heads are round: along a line it turns down more sharply than up.
    #[test]
    fn a_cube_of_billows_without_a_seam() {
        let t = texture();
        let at = |x: usize, y: usize, z: usize, c: usize| f64::from(t[(((z % SIDE) * SIDE + y % SIDE) * SIDE + x % SIDE) * 4 + c]) / 255.0;
        for c in 0..4 {
            let step = |x: usize| (0..SIDE * SIDE).map(|k| (at(x + 1, k % SIDE, k / SIDE, c) - at(x, k % SIDE, k / SIDE, c)).abs()).sum::<f64>();
            let (seam, inside) = (step(SIDE - 1), (10..20).map(step).sum::<f64>() / 10.0);
            assert!(seam < 1.35 * inside, "channel {c}: a seam, {seam:.0} against {inside:.0}");
            let mut all: Vec<u8> = t.iter().skip(c).step_by(4 * 31).copied().collect();
            all.sort_unstable();
            assert!(all[all.len() / 50] < 100 && all[all.len() * 49 / 50] > 140, "channel {c}: {} .. {}", all[all.len() / 50], all[all.len() * 49 / 50]);
        }
        let bends: Vec<f64> = (0..40000)
            .map(|k| (k * 7 % SIDE, k * 13 % SIDE, k * 29 % SIDE))
            .map(|(x, y, z)| at(x + 2, y, z, 1) + at(x, y, z, 1) - 2.0 * at(x + 1, y, z, 1))
            .collect();
        let (creases, crests) = (bends.iter().copied().fold(0.0, f64::max), -bends.iter().copied().fold(0.0, f64::min));
        assert!(creases > 1.2 * crests, "creases {creases:.3}, crests {crests:.3}");
    }
}
