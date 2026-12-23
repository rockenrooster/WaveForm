//! What a look with a lens gets (meta "lens": any of "depth", "focus", "streaks", "sweep"; docs/SCENES.md section 1e).
//!
//! Its scene() says more of a pixel than its light, and its particles are drawn on their own: each is hidden by whatever stands before it, drawn
//! as the way it flew while the shutter was open, and as the disc a lens makes of it out of focus. When all sub-samples of a frame are in, what
//! moves fast is filled in between them and what is out of focus is blurred (shaders/post/lens.glsl), and the points are laid over that.
//!
//! A look without one is drawn as it always was, by the same program (Engine::draw).

use std::rc::Rc;

use glow::HasContext;

use crate::context::Context;
use crate::gl::{Kind, Layers, Program, Target, Texture};
use crate::shaders::{self, Asks, FULL, Lib};

/// common.glsl's WF_BLUR_MOST: the widest blur, p units.
const MOST: f64 = 0.12;
/// lens.glsl's TILE, pixels of the half-size picture.
const TILE: usize = 8;
/// Where the points find how far off the look is (shaders.rs, POINT_FRAGMENT).
pub const DEPTH_UNIT: u32 = 15;

struct Blur {
    split: Program,
    reach: Program,
    gather: Program,
    join: Program,
    /// what is behind the focus, what is before it, and the radii of both
    apart: Layers,
    tiles: [Target; 2],
    blurred: Layers,
}

pub struct Lens {
    ctx: Rc<Context>,
    /// the look's particles
    pub points: Option<Program>,
    /// the look's light, its guide (how far out of focus, how fast) and how far off it is, the last of the last sub-sample alone
    said: Layers,
    lights: Target,
    sweep: Option<(Program, Target)>,
    blur: Option<Blur>,
    copy: Program,
}

fn picture(ctx: &Rc<Context>, w: usize, h: usize, channels: usize) -> Result<Target, String> {
    let t = Texture::new(ctx, w, h, channels, Kind::Half, None)?;
    t.clamp();
    Target::new(t)
}

impl Lens {
    /// src: the scene file's text; post: lens.glsl's.
    pub fn new(ctx: &Rc<Context>, id: &str, lib: &Lib, src: &str, post: &str, asks: Asks, (w, h): (usize, usize)) -> Result<Lens, String> {
        let points = asks.particles.then(|| {
            let [vertex, geometry, fragment] = shaders::point_sources(lib, src, asks);
            Program::expanding(ctx, &vertex, &geometry, &fragment)
                .map_err(|e| format!("scene '{id}': its particles failed to compile (line numbers are for {id}.glsl):\n{e}"))
        });
        let pass = |name: &str| {
            let text = post.replacen("#version 330 core\n", &format!("#version 330 core\n#define LENS_{name}\n#line 2\n"), 1);
            let p = Program::new(ctx, &shaders::vert(), &text).map_err(|e| format!("lens.glsl, {name}, failed to compile:\n{e}"))?;
            p.select();
            for (unit, sampler) in ["u_light", "u_guide", "u_far", "u_near", "u_apart", "u_reach"].iter().enumerate() {
                p.set(sampler, &[unit as f64]);
            }
            Ok::<Program, String>(p)
        };
        let (half, wide) = ((w.div_ceil(2), h.div_ceil(2)), Kind::Half);
        let blur = asks.focus.then(|| {
            let tile = || picture(ctx, half.0.div_ceil(TILE), half.1.div_ceil(TILE), 1);
            Ok::<Blur, String>(Blur {
                split: pass("SPLIT")?,
                reach: pass("REACH")?,
                gather: pass("GATHER")?,
                join: pass("JOIN")?,
                apart: Layers::of(ctx, half, &[(4, wide), (4, wide), (2, wide)])?,
                tiles: [tile()?, tile()?],
                blurred: Layers::of(ctx, half, &[(4, wide), (4, wide)])?,
            })
        });
        let sweep = asks.sweep.then(|| Ok::<_, String>((pass("SWEEP")?, picture(ctx, w, h, 4)?)));
        let said = Layers::of(ctx, (w, h), &[(4, wide), (4, wide), (1, Kind::Float)])?;
        said.tex[2].filter(glow::NEAREST, glow::NEAREST);
        Ok(Lens {
            ctx: ctx.clone(),
            points: points.transpose()?,
            said,
            lights: picture(ctx, w, h, 4)?,
            sweep: sweep.transpose()?,
            blur: blur.transpose()?,
            copy: pass("COPY")?,
        })
    }

    /// A frame begins: nothing seen yet.
    pub fn begin(&self) {
        self.said.clear();
        self.lights.clear();
    }

    /// The next full-screen pass is the look's own, one sub-sample added to the last; how far off things are is this one's alone.
    pub fn look(&self) {
        self.said.draw_into();
        // SAFETY: state of this context; blending goes off for every picture when the frame is done.
        unsafe {
            self.ctx.gl.enable(glow::BLEND);
            self.ctx.gl.disable_draw_buffer(glow::BLEND, 2);
        }
    }

    /// The next points are the look's, in the sub-sample just drawn.
    pub fn light(&self) {
        self.lights.draw_into();
        self.said.tex[2].bind(DEPTH_UNIT);
        // SAFETY: as above.
        unsafe { self.ctx.gl.enable(glow::BLEND) };
    }

    fn run(&self, p: &Program, size: (usize, usize), read: &[(u32, &Texture)]) {
        p.select();
        read.iter().for_each(|(unit, t)| t.bind(*unit));
        p.set("u_size", &[size.0 as f64, size.1 as f64]);
        p.draw(glow::TRIANGLES, 0, FULL);
        // SAFETY: hands the commands so far to the card.
        unsafe { self.ctx.gl.flush() };
    }

    /// Every sub-sample is in: the frame's light, through the lens, into `to`. step: seconds between two sub-samples.
    pub fn finish(&self, to: &Target, step: f64) {
        let gl = &self.ctx.gl;
        // SAFETY: state of this context.
        unsafe { gl.disable(glow::BLEND) };
        let [light, guide, _] = &self.said.tex[..] else { unreachable!() };
        let whole = (to.tex.w, to.tex.h);
        let mut light = light;
        if let Some((p, swept)) = &self.sweep {
            swept.draw_into();
            p.select();
            p.set("u_step", &[step]);
            self.run(p, whole, &[(0, light), (1, guide)]);
            light = &swept.tex;
        }
        if let Some(b) = &self.blur {
            let half = (b.apart.tex[0].w, b.apart.tex[0].h);
            b.apart.draw_into();
            self.run(&b.split, half, &[(0, light), (1, guide)]);
            b.apart.tex.iter().for_each(Texture::mipmaps);
            let [far, near, apart] = &b.apart.tex[..] else { unreachable!() };
            let tile = (b.tiles[0].tex.w, b.tiles[0].tex.h);
            let reach = (MOST * 0.5 * half.1 as f64 / TILE as f64).ceil() + 1.0;
            for (k, (into, wide)) in b.tiles.iter().zip([0.0, reach]).enumerate() {
                into.draw_into();
                b.reach.select();
                b.reach.set("u_wide", &[wide]);
                self.run(&b.reach, tile, &[(4, apart), (5, &b.tiles[1 - k].tex)]);
            }
            b.blurred.draw_into();
            self.run(&b.gather, half, &[(2, far), (3, near), (4, apart), (5, &b.tiles[1].tex)]);
            to.draw_into();
            self.run(&b.join, whole, &[(0, light), (1, guide), (2, &b.blurred.tex[0]), (3, &b.blurred.tex[1])]);
        } else {
            to.draw_into();
            self.run(&self.copy, whole, &[(0, light)]);
        }
        if self.points.is_some() {
            // SAFETY: as above; added light, then off again.
            unsafe { gl.enable(glow::BLEND) };
            self.run(&self.copy, whole, &[(0, &self.lights.tex)]);
            // SAFETY: as above.
            unsafe { gl.disable(glow::BLEND) };
        }
    }
}
