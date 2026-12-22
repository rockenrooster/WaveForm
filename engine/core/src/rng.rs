//! numpy's random numbers, as far as the engine uses them (`np.random.default_rng(seed)`): PCG64 seeded through
//! SeedSequence, `integers` (numpy's own method for each integer width, its 32-bit buffering included), `uniform`
//! (53-bit doubles), `normal` (its ziggurat) and `permutation`. The draws are numpy's own to the bit (docs/RUST_PORT_PLAN.md
//! 4.4): the 64x64x64 noise texture (seed 7), mood's 300 windows (seed 0), Voltage's arcs (seeds from 734), Kintsugi's cracks.

use crate::ziggurat::{F, K, W};

const INIT_A: u32 = 0x43b0_d7e5;
const MULT_A: u32 = 0x931e_8875;
const INIT_B: u32 = 0x8b51_f9dd;
const MULT_B: u32 = 0x58f3_8ded;
const MIX_MULT_L: u32 = 0xca01_f9dd;
const MIX_MULT_R: u32 = 0x4973_f715;
const XSHIFT: u32 = 16;
const POOL_SIZE: usize = 4;

fn hashmix(value: u32, hash_const: &mut u32) -> u32 {
    let mut value = value ^ *hash_const;
    *hash_const = hash_const.wrapping_mul(MULT_A);
    value = value.wrapping_mul(*hash_const);
    value ^ (value >> XSHIFT)
}

fn mix(x: u32, y: u32) -> u32 {
    let r = MIX_MULT_L.wrapping_mul(x).wrapping_sub(MIX_MULT_R.wrapping_mul(y));
    r ^ (r >> XSHIFT)
}

/// numpy's SeedSequence for a whole-number seed (no spawn key), pool of 4 words.
pub struct SeedSequence {
    pool: [u32; POOL_SIZE],
}

impl SeedSequence {
    pub fn new(seed: u128) -> SeedSequence {
        // _int_to_uint32_array: the seed's 32-bit words, least significant first; 0 is one word
        let mut entropy = Vec::new();
        let mut n = seed;
        if n == 0 {
            entropy.push(0);
        }
        while n > 0 {
            entropy.push(n as u32);
            n >>= 32;
        }
        let mut pool = [0u32; POOL_SIZE];
        let mut hash_const = INIT_A;
        for (i, slot) in pool.iter_mut().enumerate() {
            *slot = hashmix(entropy.get(i).copied().unwrap_or(0), &mut hash_const);
        }
        for i_src in 0..POOL_SIZE {
            for i_dst in 0..POOL_SIZE {
                if i_src != i_dst {
                    let h = hashmix(pool[i_src], &mut hash_const);
                    pool[i_dst] = mix(pool[i_dst], h);
                }
            }
        }
        for &word in entropy.iter().skip(POOL_SIZE) {
            for slot in pool.iter_mut() {
                let h = hashmix(word, &mut hash_const);
                *slot = mix(*slot, h);
            }
        }
        SeedSequence { pool }
    }

    /// generate_state(n_words, uint32)
    pub fn generate_state_u32(&self, n_words: usize) -> Vec<u32> {
        let mut hash_const = INIT_B;
        (0..n_words)
            .map(|i| {
                let mut v = self.pool[i % POOL_SIZE] ^ hash_const;
                hash_const = hash_const.wrapping_mul(MULT_B);
                v = v.wrapping_mul(hash_const);
                v ^ (v >> XSHIFT)
            })
            .collect()
    }

    /// generate_state(n_words, uint64): pairs of 32-bit words, little-endian
    pub fn generate_state_u64(&self, n_words: usize) -> Vec<u64> {
        self.generate_state_u32(n_words * 2).chunks_exact(2).map(|w| u64::from(w[0]) | (u64::from(w[1]) << 32)).collect()
    }
}

const PCG_MULT: u128 = (0x2360_ed05_1fc6_5da4u128 << 64) | 0x4385_df64_9fcc_f645;

/// numpy's PCG64 (XSL-RR 128/64) with its buffered 32-bit draws.
pub struct Pcg64 {
    state: u128,
    inc: u128,
    has_u32: bool,
    u32_buf: u32,
}

impl Pcg64 {
    /// `np.random.default_rng(seed)`'s bit generator.
    pub fn new(seed: u128) -> Pcg64 {
        let s = SeedSequence::new(seed).generate_state_u64(4);
        let initstate = (u128::from(s[0]) << 64) | u128::from(s[1]);
        let initseq = (u128::from(s[2]) << 64) | u128::from(s[3]);
        let mut rng = Pcg64 { state: 0, inc: (initseq << 1) | 1, has_u32: false, u32_buf: 0 };
        rng.step();
        rng.state = rng.state.wrapping_add(initstate);
        rng.step();
        rng
    }

    fn step(&mut self) {
        self.state = self.state.wrapping_mul(PCG_MULT).wrapping_add(self.inc);
    }

    pub fn next_u64(&mut self) -> u64 {
        self.step();
        let s = self.state;
        ((s >> 64) as u64 ^ s as u64).rotate_right((s >> 122) as u32)
    }

    /// The low half of a 64-bit draw, then its high half.
    pub fn next_u32(&mut self) -> u32 {
        if self.has_u32 {
            self.has_u32 = false;
            return self.u32_buf;
        }
        let next = self.next_u64();
        self.has_u32 = true;
        self.u32_buf = (next >> 32) as u32;
        next as u32
    }

    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }

    /// Generator.uniform(low, high): low + (high - low) * a 53-bit double.
    pub fn uniform(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next_f64()
    }

    /// Generator.normal(mean, sd).
    pub fn normal(&mut self, mean: f64, sd: f64) -> f64 {
        mean + sd * self.standard_normal()
    }

    fn standard_normal(&mut self) -> f64 {
        const R: f64 = 3.654_152_885_361_009;
        const INV_R: f64 = 0.273_661_237_329_758_3;
        loop {
            let r = self.next_u64();
            let (i, r) = ((r & 0xff) as usize, r >> 8);
            let far = (r >> 1) & 0x000f_ffff_ffff_ffff;
            let x = far as f64 * f64::from_bits(W[i]);
            let x = if r & 1 == 1 { -x } else { x };
            if far < K[i] {
                return x; // 99.3 % of the time
            }
            if i == 0 {
                loop {
                    let xx = -INV_R * (-self.next_f64()).ln_1p();
                    let yy = -(-self.next_f64()).ln_1p();
                    if yy + yy > xx * xx {
                        return if (far >> 8) & 1 == 1 { -(R + xx) } else { R + xx };
                    }
                }
            }
            let (f0, f1) = (f64::from_bits(F[i - 1]), f64::from_bits(F[i]));
            if (f0 - f1) * self.next_f64() + f1 < (-0.5 * x * x).exp() {
                return x;
            }
        }
    }

    /// Generator.permutation(n).
    pub fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut out: Vec<usize> = (0..n).collect();
        for i in (1..n as u32).rev() {
            let mask = u32::MAX >> i.leading_zeros(); // draws under the next power of two, until one is not past i
            let j = loop {
                let v = self.next_u32() & mask;
                if v <= i {
                    break v;
                }
            };
            out.swap(i as usize, j as usize);
        }
        out
    }

    /// Generator.integers(0, 256, n, dtype=np.uint8): bytes from 32-bit draws, low byte first.
    pub fn bytes_u8(&mut self, n: usize) -> Vec<u8> {
        let (mut buf, mut left) = (0u32, 0);
        (0..n)
            .map(|_| {
                if left == 0 {
                    buf = self.next_u32();
                    left = 3;
                } else {
                    buf >>= 8;
                    left -= 1;
                }
                buf as u8
            })
            .collect()
    }

    /// Generator.integers(low, high, n) of int64 (high excluded), by Lemire's method as numpy draws them.
    pub fn integers_i64(&mut self, low: i64, high: i64, n: usize) -> Vec<i64> {
        assert!(low < high, "low >= high");
        let rng = (high - 1).wrapping_sub(low) as u64;
        let off = low as u64;
        (0..n)
            .map(|_| {
                let v = if rng == 0 {
                    0
                } else if rng < 0xffff_ffff {
                    u64::from(self.lemire_u32(rng as u32))
                } else if rng == 0xffff_ffff {
                    u64::from(self.next_u32())
                } else if rng == u64::MAX {
                    self.next_u64()
                } else {
                    self.lemire_u64(rng)
                };
                off.wrapping_add(v) as i64
            })
            .collect()
    }

    fn lemire_u32(&mut self, rng: u32) -> u32 {
        let excl = rng + 1;
        let mut m = u64::from(self.next_u32()) * u64::from(excl);
        let mut leftover = m as u32;
        if leftover < excl {
            let threshold = (u32::MAX - rng) % excl;
            while leftover < threshold {
                m = u64::from(self.next_u32()) * u64::from(excl);
                leftover = m as u32;
            }
        }
        (m >> 32) as u32
    }

    fn lemire_u64(&mut self, rng: u64) -> u64 {
        let excl = rng + 1;
        let mut x = self.next_u64();
        let mut leftover = x.wrapping_mul(excl);
        if leftover < excl {
            let threshold = (u64::MAX - rng) % excl;
            while leftover < threshold {
                x = self.next_u64();
                leftover = x.wrapping_mul(excl);
            }
        }
        ((u128::from(x) * u128::from(excl)) >> 64) as u64
    }
}

/// The 64x64x64 RGBA noise texture (gl.Engine: `default_rng(7).integers(0, 256, 64**3 * 4, dtype=np.uint8)`).
pub fn noise_texture() -> Vec<u8> {
    Pcg64::new(7).bytes_u8(64 * 64 * 64 * 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FNV-1a, 64 bit: the fixture keeps a whole texture's hash, not the texture.
    pub fn fnv1a(data: &[u8]) -> u64 {
        data.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
    }

    fn fixture() -> serde_json::Value {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/rng.json");
        serde_json::from_str(&std::fs::read_to_string(path).expect("fixtures/rng.json (tools\\parity\\dump.py rng)")).expect("rng.json")
    }

    fn u64s(v: &serde_json::Value) -> Vec<u64> {
        v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().parse().unwrap()).collect()
    }

    #[test]
    fn seed_sequence_and_raw_draws_are_numpys() {
        let fx = fixture();
        for case in fx["raw"].as_array().unwrap() {
            let seed: u128 = case["seed"].as_str().unwrap().parse().unwrap();
            assert_eq!(SeedSequence::new(seed).generate_state_u64(4), u64s(&case["state"]), "seed {seed}: generate_state");
            let mut r = Pcg64::new(seed);
            let got: Vec<u64> = (0..case["next64"].as_array().unwrap().len()).map(|_| r.next_u64()).collect();
            assert_eq!(got, u64s(&case["next64"]), "seed {seed}: next64");
        }
    }

    #[test]
    fn noise_texture_is_numpys_to_the_byte() {
        let fx = fixture();
        let noise = noise_texture();
        assert_eq!(noise.len(), 1 << 20);
        let head: Vec<u8> = fx["noise"]["head"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect();
        assert_eq!(&noise[..head.len()], &head[..]);
        assert_eq!(fnv1a(&noise).to_string(), fx["noise"]["fnv1a"].as_str().unwrap());
    }

    #[test]
    fn integers_and_uniform_are_numpys() {
        let fx = fixture();
        for case in fx["integers"].as_array().unwrap() {
            let (seed, lo, hi) = (case["seed"].as_u64().unwrap() as u128, case["low"].as_i64().unwrap(), case["high"].as_i64().unwrap());
            let want: Vec<i64> = case["values"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
            assert_eq!(Pcg64::new(seed).integers_i64(lo, hi, want.len()), want, "integers({lo}, {hi}) seed {seed}");
        }
        for case in fx["uniform"].as_array().unwrap() {
            let mut r = Pcg64::new(case["seed"].as_u64().unwrap() as u128);
            for d in case["draws"].as_array().unwrap() {
                let (lo, hi, want) = (d[0].as_f64().unwrap(), d[1].as_f64().unwrap(), d[2].as_f64().unwrap());
                assert_eq!(r.uniform(lo, hi).to_bits(), want.to_bits(), "uniform({lo}, {hi}) seed {}", case["seed"]);
            }
        }
    }

    #[test]
    fn normal_and_permutation_are_numpys() {
        let fx = fixture();
        let (case, num) = (&fx["normal"], |v: &serde_json::Value| v.as_f64().unwrap());
        let mut r = Pcg64::new(case["seed"].as_u64().unwrap() as u128);
        let got: Vec<f64> = (0..case["n"].as_u64().unwrap()).map(|_| r.normal(num(&case["mean"]), num(&case["sd"]))).collect();
        assert_eq!(got[..20], case["head"].as_array().unwrap().iter().map(num).collect::<Vec<f64>>());
        let bytes: Vec<u8> = got.iter().flat_map(|v| v.to_le_bytes()).collect();
        assert_eq!(fnv1a(&bytes).to_string(), case["fnv1a"].as_str().unwrap(), "200,000 of them, the rare ways through the ziggurat too");
        for case in fx["permutation"].as_array().unwrap() {
            let n = case["n"].as_u64().unwrap() as usize;
            let bytes: Vec<u8> = Pcg64::new(case["seed"].as_u64().unwrap() as u128).permutation(n).iter().flat_map(|v| (*v as i64).to_le_bytes()).collect();
            assert_eq!(fnv1a(&bytes).to_string(), case["fnv1a"].as_str().unwrap(), "permutation({n})");
        }
    }
}
