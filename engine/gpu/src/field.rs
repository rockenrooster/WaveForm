//! Draws a look with a field of models (meta "field"; docs/SCENES.md, 1h): thousands of copies that hide each other and what is behind them, each only
//! as fine as its size in the picture asks (core::models), something thin before and between them (meta "veil"), and up to four pictures
//! that the look draws once, when it is loaded (meta "maps"). After jaserand-1985's renderer in their fork of WaveForm.
//!
//! Each sub-sample is drawn on a sheet of its own, which has a depth: first the models, then the look's full-screen pass and its particles where no model
//! is, at last the veil over what is farther than it. The sheet is then added to the look's picture.

use std::rc::Rc;

use glow::HasContext;
use serde_json::Value;
use waveform_core::first_light::{self, Flight, View};
use waveform_core::models::{self, Batch};

use crate::context::Context;
use crate::gl::{Kind, Layers, Models, Program, Target, Texture};
use crate::shaders::{self, Asks, FULL, Lib};

/// Where a look finds its maps and the song's tape, and the last pass its sheet.
pub const UNITS: [(&str, u32); 5] = [("u_map0", 17), ("u_map1", 18), ("u_map2", 19), ("u_map3", 20), ("u_tape", 21)];
const SHEET: u32 = 22;
/// Pixels that a rock may move from one sub-sample to the next, and how many times the usual sub-samples a frame may take for it.
const APART: f64 = 5.0;
const MORE: usize = 4;

pub struct Field {
    ctx: Rc<Context>,
    pub prog: Program,
    pub veil: Option<Program>,
    add: Program,
    models: Models,
    shapes: usize,
    levels: usize,
    sheet: Layers,
    maps: Vec<Target>,
}

/// What of a field a frame shows. All of it is worked out for the frame's middle; within the frame only the eye and the whole field move.
pub struct Seen {
    middle: View,
    batches: Vec<Batch>,
    /// how many sub-samples the frame takes
    pub samples: usize,
}

/// The sizes of a look's maps for a picture of 1080 rows and more.
fn sizes(maps: &Value) -> Vec<(usize, usize)> {
    let side = |v: &Value, k: usize| v[k].as_u64().unwrap_or(4) as usize;
    maps.as_array().into_iter().flatten().map(|v| (side(v, 0), side(v, 1))).collect()
}

impl Field {
    /// src: the scene file's text. add: post/add.glsl. noise: what u_noise is, which the maps are drawn from.
    pub fn new(
        ctx: &Rc<Context>,
        id: &str,
        (veil, maps): (bool, &Value),
        lib: &Lib,
        src: &str,
        add: &str,
        asks: Asks,
        (w, h): (usize, usize),
    ) -> Result<Field, String> {
        let made = |(vertex, fragment): (String, String), what: &str| {
            Program::new(ctx, &vertex, &fragment).map_err(|e| format!("scene '{id}': its {what} failed to compile (line numbers are for {id}.glsl):\n{e}"))
        };
        let levels = models::cuts(h as u32);
        let shapes = models::ice(levels);
        // A small picture has smaller maps.
        let less = match h {
            0..400 => 4,
            400..1080 => 2,
            _ => 1,
        };
        let maps = sizes(maps).into_iter().enumerate().map(|(k, (mw, mh))| {
            let prog = made(shaders::map_sources(lib, src, asks, k), "map")?;
            Field::map(ctx, &prog, (mw / less).max(4), (mh / less).max(4))
        });
        let add = Program::new(ctx, &shaders::vert(), add).map_err(|e| format!("add.glsl failed to compile:\n{e}"))?;
        add.select();
        add.set("u_sheet", &[f64::from(SHEET)]);
        Ok(Field {
            prog: made(shaders::model_sources(lib, src, asks), "models")?,
            veil: veil.then(|| made(shaders::veil_sources(lib, src, asks), "veil")).transpose()?,
            add,
            maps: maps.collect::<Result<_, _>>()?,
            models: Models::new(ctx, &shapes)?,
            shapes: shapes.len(),
            levels,
            sheet: Layers::deep(ctx, w, h)?,
            ctx: ctx.clone(),
        })
    }

    /// One of the look's maps, with all its smaller sizes. It goes on past its right edge from its left one. It is drawn twice as fine if the card has
    /// room for that, and the card gets it in pieces, so that the desktop gets the card between them.
    fn map(ctx: &Rc<Context>, prog: &Program, w: usize, h: usize) -> Result<Target, String> {
        const PIECE: usize = 512;
        let twice = if 2 * w.max(h) <= 8192 { 2 } else { 1 };
        let blank = |w: usize, h: usize| Target::new(Texture::new(ctx, w, h, 2, Kind::Fine, None)?);
        let (made, gl) = (blank(twice * w, twice * h)?, &ctx.gl);
        made.draw_into();
        prog.select();
        prog.set("u_map_size", &[(twice * w) as f64, (twice * h) as f64]);
        // SAFETY: state of this context, put back; the draws are full-screen passes of a linked program into a whole framebuffer.
        unsafe {
            gl.disable(glow::BLEND);
            gl.enable(glow::SCISSOR_TEST);
            for y in (0..twice * h).step_by(PIECE) {
                for x in (0..twice * w).step_by(PIECE) {
                    gl.scissor(x as i32, y as i32, PIECE as i32, PIECE as i32);
                    prog.draw(glow::TRIANGLES, 0, FULL);
                    gl.finish();
                }
            }
            gl.disable(glow::SCISSOR_TEST);
        }
        let map = if twice == 1 {
            made
        } else {
            let half = blank(w, h)?;
            made.halve(&half);
            half
        };
        map.tex.mipmaps();
        map.tex.round();
        Ok(map)
    }

    /// What of the ice the eye sees at frame time `t` (seconds), of `step` seconds, `shutter` of them open; `usual`: the engine's own sub-samples.
    pub fn see(&self, flight: &Flight, (t, step, shutter): (f64, f64, f64), (w, h): (usize, usize), usual: usize) -> Seen {
        let aspect = w as f64 / h as f64;
        let middle = flight.at(t, aspect);
        let moved = Flight::moved(&middle, &flight.at(t + shutter * step, aspect));
        // A rock that flies by near the eye would be a row of copies: as many sub-samples as its way in the frame asks.
        let quick = models::quickest(&middle.eye, (w as u32, h as u32), first_light::NEAR, moved, flight.ice(&middle, t));
        let asks = if usual == 1 { 1 } else { ((quick / APART).ceil() as usize).clamp(usual, MORE * usual) };
        let samples = Flight::pictures(&middle, moved, h as u32, usual).max(asks);
        let apart = moved.map(|v| if samples > 1 { v / samples as f64 } else { 0.0 });
        let (copies, batches) = models::seen(&middle.eye, (w as u32, h as u32), (self.shapes, self.levels), first_light::NEAR, apart, flight.ice(&middle, t));
        self.models.place(&copies);
        Seen { middle, batches, samples }
    }

    /// Where the flight is at a sub-sample's own moment, told to a program of the look's that is selected.
    pub fn fly(p: &Program, view: &View, seen: &Seen) {
        let with = |v: [f64; 3], w: f64| [v[0], v[1], v[2], w];
        p.set("u_cam", &view.eye.at);
        p.set("u_cam_right", &view.eye.right);
        p.set("u_cam_up", &view.eye.up);
        p.set("u_cam_ahead", &view.eye.ahead);
        p.set("u_cam_focal", &[view.eye.focal]);
        p.set("u_cam_near", &[first_light::NEAR]);
        p.set("u_moved", &Flight::moved(&seen.middle, view));
        p.set("u_sun", &with(view.sun, view.out));
        p.set("u_dusk", &with(view.shade, view.flood));
        p.set("u_dawn", &[view.since, view.size, view.flown, view.past]);
    }

    /// The look's maps where its programs read them.
    pub fn lay(&self) {
        for (t, (_, unit)) in self.maps.iter().zip(UNITS) {
            t.tex.bind(unit);
        }
    }

    /// One sub-sample begun: the models, `prog` selected and its uniforms set. What is drawn after it shows where none of them is.
    pub fn begin(&self, seen: &Seen) {
        let gl = &self.ctx.gl;
        self.sheet.clear();
        self.prog.select();
        // SAFETY: state of this context, put back in end().
        unsafe {
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LESS);
            gl.depth_mask(true);
        }
        self.models.draw(&seen.batches);
        // SAFETY: as above. Whatever fills the picture is drawn at one depth, which is farther than any model's (shaders::MODEL_VERTEX).
        unsafe {
            gl.flush();
            gl.depth_mask(false);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE);
        }
    }

    /// Before the veil is drawn: it takes away from what is behind it, each colour by its own share.
    pub fn glass(&self) {
        // SAFETY: state of this context, put back in end().
        unsafe { self.ctx.gl.blend_func_separate(glow::ONE, glow::SRC1_COLOR, glow::ZERO, glow::SRC1_ALPHA) };
    }

    /// The sub-sample done: added to `to`, `weight` of it.
    pub fn end(&self, to: &Target, weight: f64) {
        let gl = &self.ctx.gl;
        to.draw_into();
        self.sheet.tex[0].bind(SHEET);
        self.add.select();
        self.add.set("u_weight", &[weight]);
        // SAFETY: state of this context, put back to what the engine draws scenes with.
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.blend_func(glow::ONE, glow::ONE);
        }
        self.add.draw(glow::TRIANGLES, 0, FULL);
    }
}
