//! The whole song on a tape, for a look that shows what was or will be: at any moment how hard the drums hit, the bass, how loud it
//! is and which drum hit was the last. A shader reads it with `heard()` (`shaders/scenes/first_light.glsl`). By jaserand-1985, from their
//! fork of WaveForm.

use crate::analysis::project::Features;
use crate::motion::{self, Row};

/// Moments in a row of the picture that it is handed over as, and rows.
pub const COLS: usize = 1024;
pub const ROWS: usize = 32;
/// The most moments a second.
const PACE: f64 = 60.;

pub struct Tape {
    /// Four numbers of 0 to 255 for each moment, row by row.
    pub told: Vec<u8>,
    /// Moments a second.
    pub pace: f64,
}

impl Tape {
    /// `frame` tells the four of a frame, each 0 to 1.
    pub fn new(frames: usize, fps: usize, frame: impl Fn(usize) -> [f32; 4]) -> Self {
        let (room, last) = (COLS * ROWS, frames.max(1) - 1);
        let pace = PACE.min((room - 1) as f64 * fps as f64 / frames.max(1) as f64);
        let mut told = vec![0; 4 * room];
        for (k, out) in told.chunks_exact_mut(4).enumerate() {
            // The largest of the frames that belong to it, so that no hit is lost.
            let [from, to] = [k, k + 1].map(|k| (k as f64 * fps as f64 / pace + 1e-6) as usize);
            if from > last {
                break;
            }
            for i in from..to.max(from + 1).min(last + 1) {
                for (out, v) in out.iter_mut().zip(frame(i)) {
                    *out = (*out).max((v.clamp(0., 1.) * 255. + 0.5) as u8);
                }
            }
        }
        Self { told, pace }
    }

    /// A song's, from its hit table (motion::hit_table) and its size (motion::song_gain).
    pub fn of(f: &Features, table: &[Row], song: f64) -> Self {
        let kick = |i: usize| motion::hits_at(table, i, f.fps, 0.0).0 as f32;
        // Which hit was the last one, 0 to 63 and again from 0.
        let mut hits = vec![0_u32; f.n];
        for row in table.iter().filter(|row| row[5] > 0.3) {
            hits[(row[0].max(0.) as usize).min(f.n - 1)] += 1;
        }
        let count: Vec<f32> = hits
            .iter()
            .scan(0, |sum, n| {
                *sum += n;
                Some((*sum % 64) as f32 * 4. / 255.)
            })
            .collect();
        // Where a song is loud all through, a drum stands out little: it counts as much as it does among those within a few seconds.
        let far = 12. * f.fps as f32;
        let strong: Vec<(f32, f32)> = table.iter().map(|row| row[0].max(0.)).map(|at| (at, kick((at as usize).min(f.n - 1)))).collect();
        let around = |i: usize| {
            let first = strong.partition_point(|&(at, _)| at < i as f32 - far);
            let near = strong[first..].iter().take_while(|&&(at, _)| at < i as f32 + far);
            near.map(|&(at, kick)| kick * (1. - (at - i as f32).abs() / far)).fold(0.12, f32::max)
        };
        let (energy, drop, bass, level) = (f.get("energy"), f.get("drop"), f.get("bass"), f.get("level"));
        let big = |i: usize| (song * motion::hit_gain(f64::from(energy[i]), f64::from(drop[i]))) as f32;
        Tape::new(f.n, f.fps, |i| [(kick(i) / around(i)).min(1.).powf(0.8) * (0.25 + 0.75 * big(i)), bass[i], level[i], count[i]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_of_any_length_fits_and_loses_no_hit() {
        for (seconds, fps, pace) in [(10, 60, 60.), (10, 30, 60.), (600, 60, 54.6), (3600, 30, 9.1)] {
            // A hit of one frame each second.
            let tape = Tape::new(seconds * fps, fps, |i| [f32::from(u8::from(i % fps == 7)), 0.5, i as f32 / (seconds * fps) as f32, 1.]);
            assert!((tape.pace - pace).abs() < 0.1, "{}", tape.pace);
            assert_eq!(tape.told.len(), 4 * COLS * ROWS);
            for s in 0..seconds {
                let k = ((s as f64 + 7. / fps as f64) * tape.pace + 1e-6) as usize;
                assert!([k.max(1) - 1, k, k + 1].iter().any(|k| tape.told[4 * k] == 255), "the hit of second {s} is lost");
                let loud = f64::from(tape.told[4 * k + 2]) / 255.;
                assert!((loud - s as f64 / seconds as f64).abs() < 0.12 && tape.told[4 * k + 1] == 128);
            }
            assert!(tape.told.iter().skip(4 * (seconds as f64 * tape.pace) as usize + 8).all(|&v| v == 0));
        }
    }
}
