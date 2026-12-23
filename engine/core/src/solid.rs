//! What makes a look's solid things: triangles with a depth of their own, for what light alone cannot draw (meta "solid";
//! docs/SCENES.md section 1d). A maker is a module of this crate; gpu::solid draws what it gives.

use crate::analysis::project::Features;
use crate::{heartwood, kintsugi, volcano};

/// The rows of u_state (shaders/lib/common.glsl).
pub const ROWS: usize = 16;
/// The vec4s of a vertex: a_0 .. a_4.
pub const VERTEX: usize = 5;

/// What a look remembers of the song on one frame, u_state. A shader sees one frame; a thing that breaks and mends needs this.
pub type State = [[f32; 4]; ROWS];

/// The things of one seed.
pub struct Geometry {
    /// three vertices a triangle, in any order, VERTEX vec4s each
    pub vertices: Vec<f32>,
    /// u_table: whatever else the shaders must look up, `width` vec4s a row
    pub table: Vec<f32>,
    pub width: usize,
}

/// A module that makes a look's solid things.
pub struct Maker {
    /// what meta "solid" says
    pub name: &'static str,
    /// the things of a seed (0..1): made once a render
    pub geometry: fn(f64) -> Geometry,
    /// u_state for every frame, from the song and the kick on each frame, 0..1 (badge::motion): made once a song, on the analysis' own
    /// ticks, so that every frame rate shows the same and a seek needs no run-up
    pub timeline: fn(&Features, &[f32]) -> Vec<State>,
    /// which of its numbers count seconds
    pub ages: [[bool; 4]; ROWS],
    /// where a frame says how many times the usual sub-samples it takes, 1 to 6: row, column. A few copies of a thing side by side are a
    /// blur only while they lie close, and a thing that flies apart is quick for a moment.
    pub more: (usize, usize),
    /// where the cover is in the picture on a frame, and how big, if the look moves it: middle x, y, radius
    pub place: Option<fn(&State) -> [f64; 3]>,
}

pub const MAKERS: &[Maker] = &[
    Maker { name: "kintsugi", geometry: kintsugi::geometry, timeline: kintsugi::timeline, ages: kintsugi::AGES, more: kintsugi::MORE, place: None },
    Maker {
        name: "heartwood",
        geometry: heartwood::geometry,
        timeline: heartwood::timeline,
        ages: heartwood::AGES,
        more: heartwood::MORE,
        place: Some(heartwood::place),
    },
    Maker { name: "volcano", geometry: volcano::geometry, timeline: volcano::timeline, ages: [[false; 4]; ROWS], more: (0, 0), place: None },
];

pub fn maker(name: &str) -> Option<&'static Maker> {
    MAKERS.iter().find(|m| m.name == name)
}

/// What a look remembers on one frame, and how far each number moves in it: every sub-sample gets the state of its own moment.
pub struct Moment {
    now: State,
    step: State,
}

impl Maker {
    /// Frame i of a song's timeline. A number that counts seconds runs on. Any other moves as it was moving: the smaller of the steps to
    /// and from this frame, and none where they disagree, so that what happens on the next frame (a drop) is not smeared back into this one.
    pub fn moment(&self, song: &[State], i: usize, fps: usize) -> Moment {
        let (now, before, after) = (song[i], &song[i.saturating_sub(1)], &song[(i + 1).min(song.len() - 1)]);
        let step = std::array::from_fn(|r| {
            std::array::from_fn(|c| {
                let (ahead, behind) = (after[r][c] - now[r][c], now[r][c] - before[r][c]);
                match self.ages[r][c] {
                    true => (1.0 / fps as f64) as f32,
                    false if ahead * behind > 0.0 => ahead.signum() * ahead.abs().min(behind.abs()),
                    false => 0.0,
                }
            })
        });
        Moment { now, step }
    }

    /// How many times the usual sub-samples the frame takes.
    pub fn times(&self, m: &Moment) -> usize {
        (m.now[self.more.0][self.more.1] as i64).clamp(1, 6) as usize
    }
}

impl Moment {
    /// u_state `off` of a frame from the frame's own moment.
    pub fn at(&self, off: f64) -> State {
        std::array::from_fn(|r| std::array::from_fn(|c| self.now[r][c] + off as f32 * self.step[r][c]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sub_sample_gets_its_own_moment() {
        let mut m = Maker { name: "t", geometry: kintsugi::geometry, timeline: kintsugi::timeline, ages: [[false; 4]; ROWS], more: (3, 3), place: None };
        m.ages[1][0] = true;
        let row = |a: f32, age: f32, times: f32| -> State {
            let mut s = [[0.0; 4]; ROWS];
            (s[0][0], s[1][0], s[3][3]) = (a, age, times);
            s
        };
        let song = [row(0.0, 1.0, 1.0), row(0.1, 1.5, 9.0), row(0.4, 0.0, 1.0), row(0.4, 0.5, 1.0), row(0.2, 1.0, 1.0)];
        let moved = |i: usize| m.moment(&song, i, 2).at(1.0)[0][0] - song[i][0][0];
        assert!((moved(1) - 0.1).abs() < 1e-6, "the smaller of the two steps");
        assert_eq!((moved(0), moved(2), moved(3), moved(4)), (0.0, 0.0, 0.0, 0.0), "what only begins, ends or turns moves nothing");
        assert_eq!(m.moment(&song, 1, 2).at(-0.5)[1][0], 1.25, "an age runs on at the frame rate, whatever the next frame says");
        assert_eq!((m.times(&m.moment(&song, 0, 2)), m.times(&m.moment(&song, 1, 2))), (1, 6));
    }
}
