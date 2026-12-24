//! Volcano's lava that runs, measured (`flows()` in shaders/scenes/volcano.glsl): how far down the mountain it has come, how fast it goes, whether and when it
//! reaches the sea and how much of it goes in there (`waveform-engine dev volcano-check --lava`; tests/volcano.rs).
//!
//! The owner, of the tenth draft (2026-12-24): "slow down the lava flows about 50%", "Lava never makes it to the shorlines, its should make it there and go into the
//! water and make steam where ever it touches it". A still says nothing of either.
//!
//! The grid is read back from the card as the simulation left it: lengths are the look's units, some 600 m; the sea lies at 0.

use std::path::Path;

use waveform_core::analysis::project::Features;
use waveform_core::colors::hex_to_linear;
use waveform_core::scenes::{self, read_text};

use crate::engine::{Engine, Scene, Shot};
use crate::flights::Names;

/// So thick lava is seen, and so hot it glows (0..1).
pub const THICK: f32 = 0.004;
pub const GLOWS: f32 = 0.45;

/// What is asked about: the lava on the frames of one song.
pub struct Flows<'a> {
    f: &'a Features,
    eng: Engine,
    scene: Scene,
    pal: Vec<[f32; 3]>,
    seed: f64,
    /// the grid's first row in the simulation, its rows, a cell's side, and where its first corner lies (x to the right, y away from us)
    at: usize,
    rows: usize,
    pub cell: f32,
    pub low: [f32; 2],
    /// how fast the skin goes at the most, and how soon it does (`rides()`)
    rides: [f32; 2],
    /// the rows of the shore and of the steam, and how many puffs of that rise where lava goes into the sea
    shore: usize,
    plumes: (usize, usize),
}

/// A puff of the steam that rises where lava goes into the sea: where it is about the mountain's middle, how large, how thick (0..1).
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub at: [f32; 3],
    pub size: f32,
    pub thick: f32,
}

/// The grid at a moment, a row after the other, the one nearest to us first.
pub struct Grid {
    pub wide: usize,
    pub cell: f32,
    pub low: [f32; 2],
    /// how high the rock is, how thick the lava on it, how hot, how long it has lain there
    pub lies: Vec<[f32; 4]>,
    /// how fast the mass goes (to the right, away from us)
    pub goes: Vec<[f32; 4]>,
    rides: [f32; 2],
}

/// What a moment has to say.
#[derive(Clone, Debug, Default)]
pub struct Reach {
    /// how far down (toward us, from the mountain's middle) the lowest lava lies that glows, and how high over the sea that is
    pub down: f32,
    pub high: f32,
    /// square units on which lava glows, off the lake
    pub glows: f32,
    /// cubic units of all the lava there is
    pub much: f32,
    /// how fast the skin goes where it glows, units a second: the middle one, and what the fastest tenth goes at least
    pub fast: [f32; 2],
    /// units of the shore at which glowing lava goes into the sea, and in how many places
    pub shore: f32,
    pub mouths: usize,
}

impl<'a> Flows<'a> {
    pub fn new(root: &Path, f: &'a Features, look: &str, seed: f64) -> Result<Flows<'a>, String> {
        let mut eng = Engine::new(root, 320, 180, 1)?;
        eng.shutter = 0.0;
        let scene = eng.load_bare(look)?;
        let src = read_text(&scenes::scenes_dir(root).join(format!("{look}.glsl")))?;
        let names = Names::of(&src);
        let need = |name: &str| names.get(name).ok_or_else(|| format!("the look has no `const ... {name} = ...`"));
        let low = src
            .split("FLOW_LOW = vec2(")
            .nth(1)
            .and_then(|s| s.split(')').next())
            .map(|s| s.split(',').filter_map(|v| v.trim().parse::<f32>().ok()).collect::<Vec<_>>())
            .filter(|v| v.len() == 2)
            .ok_or("the look has no `FLOW_LOW = vec2(x, y)`")?;
        let pal = scenes::palette_hex(root)?.iter().find(|p| p.0 == "ember").ok_or("no palette \"ember\"")?.1.iter().map(|h| hex_to_linear(h)).collect();
        Ok(Flows {
            f,
            at: need("FLOW_AT")? as usize,
            rows: need("FLOW_ROWS")? as usize,
            cell: need("FLOW_CELL")? as f32,
            low: [low[0], low[1]],
            rides: [names.get("RIDES").unwrap_or(0.62) as f32, 7.5],
            shore: need("SEA_AT")? as usize,
            plumes: (need("PLUME_AT")? as usize, (need("RISEN")? + need("COUGHS")?) as usize),
            eng,
            scene,
            pal,
            seed,
        })
    }

    /// The grid on frame i.
    pub fn grid(&mut self, i: usize) -> Grid {
        let shot = Shot { mix: 0.0, pal: &self.pal, seed: self.seed, fade: 1.0, overlay: 0.0 };
        self.eng.draw_frame(self.f, i, &mut self.scene, None, None, &shot);
        let [lies, goes] = [0, 1].map(|field| self.scene.state(field, self.at, self.rows));
        Grid { wide: lies.len() / self.rows, cell: self.cell, low: self.low, lies, goes, rides: self.rides }
    }

    /// Where lava goes into the sea on the frame asked about last (x, z about the mountain's middle), and how much of it there, units squared a second.
    pub fn mouths(&self) -> Vec<([f32; 2], f32)> {
        let place = |k: usize| self.low[0] + (k as f32 + 0.5) * self.cell;
        self.scene.state(0, self.shore, 1).iter().enumerate().filter(|(_, c)| c[1] > 0.0002).map(|(k, c)| ([place(k), c[0]], c[1])).collect()
    }

    /// The steam over the shore on the frame asked about last.
    pub fn steam(&self) -> Vec<Puff> {
        let (at, thick) = (self.scene.state(0, self.plumes.0, 1), self.scene.state(0, self.plumes.0 + 1, 1));
        let all = at.iter().zip(&thick).take(self.plumes.1);
        all.filter(|(a, k)| a[3] > 0.0 && k[0] > 0.0).map(|(a, k)| Puff { at: [a[0], a[1], a[2]], size: a[3], thick: k[0] }).collect()
    }
}

impl Grid {
    /// Where cell n lies, about the mountain's middle.
    pub fn place(&self, n: usize) -> [f32; 2] {
        [self.low[0] + ((n % self.wide) as f32 + 0.5) * self.cell, self.low[1] + ((n / self.wide) as f32 + 0.5) * self.cell]
    }

    /// How fast the skin goes there (rides() in the look).
    pub fn skin(&self, n: usize) -> f32 {
        let s = self.goes[n][0].hypot(self.goes[n][1]);
        let on = ((s - 0.004) / 0.026).clamp(0.0, 1.0);
        self.rides[0] * (1.0 - (-self.rides[1] * s).exp()) * on * on * (3.0 - 2.0 * on)
    }

    pub fn hot(&self, n: usize) -> bool {
        self.lies[n][1] > THICK && self.lies[n][2] > GLOWS
    }

    /// The lake and what lies about it is left out: `from`, how far down the slope what is asked about begins.
    pub fn reach(&self, from: f32) -> Reach {
        let mut r = Reach { down: 9.0, ..Reach::default() };
        let mut fast = Vec::new();
        let mut sea = vec![false; self.wide];
        for n in 0..self.lies.len() {
            let l = self.lies[n];
            r.much += l[1] * self.cell * self.cell;
            let p = self.place(n);
            if p[1] > from || !self.hot(n) {
                continue;
            }
            r.glows += self.cell * self.cell;
            fast.push(self.skin(n));
            if p[1] < r.down {
                (r.down, r.high) = (p[1], l[0]);
            }
            // (at the water's edge: it lies on land, and the cell before it is sea)
            if n >= self.wide && l[0] >= 0.0 && self.lies[n - self.wide][0] < 0.0 {
                sea[n % self.wide] = true;
            }
        }
        if !fast.is_empty() {
            fast.sort_by(f32::total_cmp);
            r.fast = [fast[fast.len() / 2], fast[fast.len() * 9 / 10]];
        }
        r.shore = sea.iter().filter(|s| **s).count() as f32 * self.cell;
        // (streams that stand closer to each other than a twentieth of a unit are one)
        let gap = (0.05 / self.cell).ceil() as usize;
        let mut dry = gap;
        for s in sea {
            if s && dry >= gap {
                r.mouths += 1;
            }
            dry = if s { 0 } else { dry + 1 };
        }
        r
    }

    /// The mountain from above, north up: its rock lit from the left, the sea blue, the lava by its heat. 8 bits a channel, three channels.
    pub fn map(&self) -> (usize, usize, Vec<u8>) {
        let (w, h) = (self.wide, self.lies.len() / self.wide);
        let mut px = Vec::with_capacity(w * h * 3);
        for y in (0..h).rev() {
            for x in 0..w {
                let n = y * w + x;
                let l = self.lies[n];
                let slope = |d: usize, m: usize| if d > 0 { (l[0] - self.lies[m][0]) / self.cell } else { 0.0 };
                let lit = (0.45 + 0.35 * slope(x, n.saturating_sub(1)) + 0.12 * slope(y, n.saturating_sub(w))).clamp(0.05, 1.0);
                let mut c = if l[0] < 0.0 { [0.05, 0.12, 0.30] } else { [0.45 * lit, 0.45 * lit, 0.47 * lit] };
                if l[1] > 0.0015 {
                    let (z, thick) = (l[2].clamp(0.0, 1.0), (l[1] / 0.05).clamp(0.25, 1.0));
                    c = [0.15 + 0.85 * z, (1.3 * z - 0.45).max(0.0) * (0.5 + 0.5 * thick), (2.0 * z - 1.6).max(0.0)];
                }
                px.extend(c.map(|v| (v * 255.0).clamp(0.0, 255.0) as u8));
            }
        }
        (w, h, px)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two streams of a small grid run into the sea, one stops on land, one that is cold does not count.
    #[test]
    fn what_goes_into_the_sea_is_counted() {
        let (wide, rows) = (40, 6);
        let mut g =
            Grid { wide, cell: 0.05, low: [-1.0, -4.0], lies: vec![[0.0; 4]; wide * rows], goes: vec![[0.2, 0.0, 0.0, 0.0]; wide * rows], rides: [0.6, 7.5] };
        for n in 0..wide * rows {
            g.lies[n][0] = (n / wide) as f32 * 0.1 - 0.15;
        }
        for (x, to, heat) in [(3, 2, 0.9), (4, 2, 0.9), (20, 2, 0.8), (30, 4, 0.9), (36, 2, 0.1)] {
            for y in to..rows {
                g.lies[y * wide + x] = [g.lies[y * wide + x][0], 0.02, heat, 1.0];
            }
        }
        let r = g.reach(0.0);
        assert_eq!((r.mouths, (r.shore / g.cell).round() as usize), (2, 3));
        assert!((r.down - g.place(2 * wide)[1]).abs() < 1e-6 && r.high > 0.0);
        assert!(r.fast[0] > 0.4 && r.fast[0] < 0.6);
        assert_eq!(g.map().2.len(), wide * rows * 3);
    }
}
