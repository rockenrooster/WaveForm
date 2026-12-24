//! Draws a look's solid things (core::solid makes them; docs/SCENES.md section 1d).
//!
//! The scene's own file has the shaders, main() and all: WF_SOLID_VERTEX and WF_SOLID_FRAGMENT (two outputs), and WF_SHADE beside
//! WF_SOLID_VERTEX for the same triangles seen from the look's lamp. Every sub-sample they are drawn first, at its own moment and
//! jitter, with anti-aliased edges, into u_solid and u_solid_z; the scene's pass then has them to read, and so do its particles.

use std::cell::RefCell;
use std::rc::Rc;

use glow::HasContext;
use waveform_core::solid::{Maker, VERTEX};

use crate::context::Context;
use crate::gl::{Kind, Layers, Mesh, Program, Texture};
use crate::shaders::{self, Asks, Lib, STRIPS};

/// Where a look with solids finds them.
pub const UNITS: [(&str, u32); 4] = [("u_solid", 10), ("u_solid_z", 11), ("u_shade", 12), ("u_table", 13)];
/// The lamp's picture of them: this many pixels a side.
const SHADE: usize = 2048;

pub struct Solid {
    ctx: Rc<Context>,
    pub maker: &'static Maker,
    pub prog: Program,
    /// draws them as the lamp sees them
    pub dark: Program,
    /// what they are drawn into, several looks a pixel
    many: Layers,
    /// one colour a pixel: u_solid and u_solid_z
    pub drawn: Layers,
    /// how deep they lie, seen from the lamp: u_shade
    shade: Layers,
    made: Option<Made>,
    /// set by listen(): how many numbers it says of a point, and what it said last
    said: Option<(usize, RefCell<Vec<f32>>)>,
}

/// The things of one seed on the card.
struct Made {
    seed: f64,
    mesh: Mesh,
    table: Texture,
}

impl Solid {
    /// src: the scene file's text. samples: the engine's own.
    pub fn new(
        ctx: &Rc<Context>,
        id: &str,
        maker: &'static Maker,
        lib: &Lib,
        src: &str,
        asks: Asks,
        (w, h): (usize, usize),
        samples: usize,
    ) -> Result<Solid, String> {
        let [seen, dark] = shaders::solid_sources(lib, src, asks).map(|(vertex, fragment)| {
            Program::new(ctx, &vertex, &fragment).map_err(|e| format!("scene '{id}': its solids failed to compile (line numbers are for {id}.glsl):\n{e}"))
        });
        Solid::with(ctx, maker, seen?, dark?, (w, h), samples)
    }

    /// The same, drawn by these two programs.
    pub fn with(ctx: &Rc<Context>, maker: &'static Maker, prog: Program, dark: Program, (w, h): (usize, usize), samples: usize) -> Result<Solid, String> {
        // The fewer sub-samples a picture has, the more each pixel's edges are sampled here: 8 to 16 looks at an edge in all.
        let looks = if samples == 1 { 8 } else { 4 };
        let drawn = Layers::pair(ctx, w, h)?;
        for t in &drawn.tex {
            t.mipmaps(); // a look can blur them smoothly (textureLod)
        }
        Ok(Solid {
            ctx: ctx.clone(),
            maker,
            prog,
            dark,
            many: Layers::many(ctx, w, h, looks)?,
            drawn,
            shade: Layers::depth(ctx, SHADE)?,
            made: None,
            said: None,
        })
    }

    /// From now on nothing is drawn: `prog`, the look's own vertex stage (Program::asked), is asked about points instead.
    pub fn listen(&mut self, prog: Program, each: usize) {
        (self.prog, self.made, self.said) = (prog, None, Some((each, RefCell::default())));
    }

    /// The points it is asked about: vertices as a maker gives them.
    pub fn ask(&mut self, points: &[f32]) -> Result<(), String> {
        let table = Texture::new(&self.ctx, 1, 1, 4, Kind::Float, None)?;
        self.made = Some(Made { seed: 0.0, mesh: Mesh::new(&self.ctx, points, VERTEX, &[&self.prog])?, table });
        Ok(())
    }

    /// What it said of every point, `each` numbers, on the frame drawn last.
    pub fn said(&self) -> Vec<f32> {
        self.said.as_ref().map(|s| s.1.take()).unwrap_or_default()
    }

    /// The things of this render's seed on the card: made once, and again only for another seed.
    pub fn ready(&mut self, seed: f64) -> Result<(), String> {
        if self.said.is_some() || self.made.as_ref().is_some_and(|m| m.seed == seed) {
            return Ok(());
        }
        self.made = None;
        let g = (self.maker.geometry)(seed);
        let table: Vec<u8> = g.table.iter().flat_map(|v| v.to_le_bytes()).collect();
        let table = Texture::new(&self.ctx, g.width, g.table.len() / (4 * g.width), 4, Kind::Float, Some(&table))?;
        table.filter(glow::NEAREST, glow::NEAREST);
        self.made = Some(Made { seed, mesh: Mesh::new(&self.ctx, &g.vertices, VERTEX, &[&self.prog, &self.dark])?, table });
        Ok(())
    }

    /// The look's table where a program reads it (its simulation runs before anything is drawn).
    pub fn lay(&self) {
        if let Some(made) = &self.made {
            made.table.bind(UNITS[3].1);
        }
    }

    /// All of them, as program k of the mesh draws them: a piece at a time (Engine::pass says why).
    fn triangles(&self, made: &Made, k: usize) {
        let step = (made.mesh.count as usize / 3).div_ceil(STRIPS) * 3;
        for first in (0..made.mesh.count).step_by(step.max(3)) {
            made.mesh.draw(k, glow::TRIANGLES, first, (step as i32).min(made.mesh.count - first));
            // SAFETY: hands the commands so far to the card.
            unsafe { self.ctx.gl.flush() };
        }
    }

    /// Their depth from the look's lamp: once a frame, its uniforms set.
    pub fn lamp(&self) {
        let (Some(made), None) = (&self.made, &self.said) else { return };
        let gl = &self.ctx.gl;
        self.shade.clear();
        self.dark.select();
        // SAFETY: state of this context, put back.
        unsafe {
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
        }
        self.triangles(made, 1);
        // SAFETY: as above.
        unsafe { gl.disable(glow::DEPTH_TEST) };
    }

    /// One sub-sample of them, its uniforms set, resolved to one colour a pixel. Everything a pixel's looks do not hit stays 0, so what
    /// is read back is weighted by how much of the pixel is covered. Leaves blending off.
    pub fn draw(&self) {
        let Some(made) = &self.made else { return };
        if let Some((each, said)) = &self.said {
            said.replace(made.mesh.ask(0, *each).expect("what the look's vertex stage says"));
            return;
        }
        let gl = &self.ctx.gl;
        self.shade.tex[0].bind(UNITS[2].1);
        self.lay();
        self.many.clear();
        self.prog.select();
        // SAFETY: state of this context, put back.
        unsafe {
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
        }
        self.triangles(made, 0);
        // SAFETY: as above.
        unsafe { gl.disable(glow::DEPTH_TEST) };
        self.many.resolve(&self.drawn);
        for (t, (_, unit)) in self.drawn.tex.iter().zip(UNITS) {
            t.mipmaps();
            t.bind(unit);
        }
    }
}
