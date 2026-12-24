//! A look's simulation (meta "sim", docs/SCENES.md section 1f): water, a thick liquid or cloth on a grid of cells, which goes forward tick by tick
//! from the song's first moment by the look's own tick() (shaders/lib/sim.glsl).
//!
//! The state at a frame depends on the song up to it and on nothing else, so a still of any frame is the frame of the video. States are kept every
//! few seconds, for whoever goes back and forth in a song.

use std::rc::Rc;

use glow::HasContext;
use serde_json::Value;

use crate::context::Context;
use crate::gl::{Kind, Layers, Program};
use crate::shaders::{self, Asks, FULL, Lib};

/// Where a look finds its two fields.
pub const UNITS: [(&str, u32); 2] = [("u_sim", 9), ("u_sim1", 14)];
/// A state is kept this often, seconds, at most so many of a song, and all of them take no more of the card's memory than this, bytes.
const KEEP: usize = 8;
const KEPT: usize = 48;
const ROOM: usize = 512 << 20;

/// How many frames lie between two states that are kept of a song of n: a grid so large that they would fill the card (Volcano's is 23 MB) keeps fewer.
fn every(size: (usize, usize), fields: usize, n: usize, fps: usize) -> usize {
    let most = (ROOM / (size.0 * size.1 * fields * 16)).clamp(1, KEPT);
    (KEEP * fps).max(n.div_ceil(most))
}

pub struct Sim {
    ctx: Rc<Context>,
    pub prog: Program,
    state: [Layers; 2],
    front: usize,
    size: (usize, usize),
    fields: usize,
    rate: usize,
    /// which run the states are of (Engine::simulate), and the last frame that is in the one in front
    run: u64,
    at: Option<usize>,
    kept: Vec<(usize, Layers)>,
}

fn grid(ctx: &Rc<Context>, size: (usize, usize), fields: usize) -> Result<Layers, String> {
    Layers::of(ctx, size, &vec![(4, Kind::Float); fields])
}

impl Sim {
    /// how: the look's meta "sim": {"size": [cells across, up], "rate": ticks a second, "fields": 1 or 2}.
    pub fn new(ctx: &Rc<Context>, id: &str, how: &Value, lib: &Lib, src: &str, asks: Asks) -> Result<Sim, String> {
        let wrong = || format!("scene '{id}': \"sim\" must be {{\"size\": [across, up], \"rate\": ticks a second, \"fields\": 1 or 2}}");
        let number = |v: &Value, from: u64, to: u64| v.as_u64().filter(|n| (from..=to).contains(n)).map(|n| n as usize).ok_or_else(wrong);
        let size = (number(&how["size"][0], 1, 2048)?, number(&how["size"][1], 1, 2048)?);
        let (rate, fields) = (number(&how["rate"], 60, 3840)?, how.get("fields").map_or(Ok(1), |f| number(f, 1, 2))?);
        let (vertex, fragment) = shaders::sim_sources(lib, src, asks);
        let prog =
            Program::new(ctx, &vertex, &fragment).map_err(|e| format!("scene '{id}': its tick failed to compile (line numbers are for {id}.glsl):\n{e}"))?;
        let state = [grid(ctx, size, fields)?, grid(ctx, size, fields)?];
        Ok(Sim { ctx: ctx.clone(), prog, state, front: 0, size, fields, rate, run: 0, at: None, kept: Vec::new() })
    }

    /// The first frame that is still to be run through to have frame i's state, in this run: from where it stands, or from a state kept before i.
    pub fn from(&mut self, run: u64, i: usize) -> usize {
        if self.run != run {
            (self.run, self.at) = (run, None);
            self.kept.clear();
        }
        let near = self.kept.iter().rev().find(|k| k.0 <= i);
        if self.at.is_none_or(|at| at > i || near.is_some_and(|k| k.0 > at)) {
            self.at = near.map(|k| k.0);
            match near {
                Some((_, state)) => state.resolve(&self.state[self.front]),
                None => self.state[self.front].clear(),
            }
        }
        self.at.map_or(0, |at| at + 1)
    }

    /// Frame j of n, its music's uniforms set in `prog`, which is selected: as many ticks as it takes from the frame before.
    pub fn step(&mut self, j: usize, n: usize, fps: usize) {
        let per = self.rate.div_ceil(fps);
        let dt = 1.0 / (per * fps) as f64;
        self.tell(&self.prog);
        self.prog.set("u_tick_dt", &[dt]);
        for k in 0..per {
            let late = (k as f64 + 1.0 - per as f64) * dt;
            self.prog.set("u_tick", &[(j * per + k) as f64]);
            self.prog.set("u_late", &[late]);
            self.prog.set("u_time", &[j as f64 / fps as f64 + late]);
            self.bind();
            self.state[1 - self.front].draw_into();
            self.prog.draw(glow::TRIANGLES, 0, FULL);
            self.front = 1 - self.front;
        }
        self.at = Some(j);
        if j.is_multiple_of(every(self.size, self.fields, n, fps)) && self.kept.last().is_none_or(|k| k.0 < j) {
            // one that cannot be kept is only slower to come back to
            if let Ok(copy) = grid(&self.ctx, self.size, self.fields) {
                self.state[self.front].resolve(&copy);
                self.kept.push((j, copy));
            }
        }
        if j.is_multiple_of(32) {
            // SAFETY: hands the commands so far to the card.
            unsafe { self.ctx.gl.flush() };
        }
    }

    /// The state where a program reads it.
    pub fn bind(&self) {
        for (t, (_, unit)) in self.state[self.front].tex.iter().zip(UNITS) {
            t.bind(unit);
        }
    }

    /// Rows first .. first + rows of a field, as the last tick left them (flights.rs). Waits for the card.
    pub fn rows(&self, field: u32, first: usize, rows: usize) -> Vec<[f32; 4]> {
        self.state[self.front].rows(field, first, rows)
    }

    /// How large the grid is, for a program of the look, which is selected.
    pub fn tell(&self, p: &Program) {
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        p.set("u_sim_size", &[w, h, 1.0 / w, 1.0 / h]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_states_of_a_long_song_leave_the_card_room() {
        let (small, large) = ((384, 200), (512, 1399));
        assert_eq!(every(small, 1, 180 * 60, 60), 8 * 60);
        assert_eq!(every(small, 1, 600 * 60, 60), 750);
        assert_eq!(every(large, 2, 170 * 60, 60), 8 * 60);
        for n in [100usize, 9_000, 23_000, 60_000] {
            let kept = n.div_ceil(every(large, 2, n, 60));
            assert!(kept * large.0 * large.1 * 32 <= ROOM, "{n} frames: {kept} states");
        }
    }
}
