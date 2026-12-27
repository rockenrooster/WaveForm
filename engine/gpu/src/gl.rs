//! The GL objects the engine draws with, as moderngl makes and sets them (textures, framebuffers with one colour, programs
//! with an empty vertex array). Each frees itself; all live on the thread of their context.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use glow::HasContext;

use waveform_core::models::{Batch, Copy, Shape};

use crate::context::Context;

/// What a texture holds a channel in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 8-bit, 0..1 (moderngl's "f1")
    Byte,
    /// half floats ("f2")
    Half,
    /// floats ("f4")
    Float,
    /// 16-bit, 0..1
    Fine,
}

fn formats(kind: Kind, channels: usize) -> (i32, u32, u32) {
    let base = [glow::RED, glow::RG, glow::RGB, glow::RGBA][channels - 1];
    let (sized, ty) = match kind {
        Kind::Byte => ([glow::R8, glow::RG8, glow::RGB8, glow::RGBA8], glow::UNSIGNED_BYTE),
        Kind::Half => ([glow::R16F, glow::RG16F, glow::RGB16F, glow::RGBA16F], glow::HALF_FLOAT),
        Kind::Float => ([glow::R32F, glow::RG32F, glow::RGB32F, glow::RGBA32F], glow::FLOAT),
        Kind::Fine => ([glow::R16, glow::RG16, glow::RGB16, glow::RGBA16], glow::UNSIGNED_SHORT),
    };
    (sized[channels - 1] as i32, base, ty)
}

pub struct Texture {
    ctx: Rc<Context>,
    id: glow::Texture,
    target: u32,
    pub w: usize,
    pub h: usize,
    format: u32,
    ty: u32,
}

impl Texture {
    /// A 2-D texture (data: its rows from the first, tightly packed; None: not filled): linear, repeating, no mipmaps.
    pub fn new(ctx: &Rc<Context>, w: usize, h: usize, channels: usize, kind: Kind, data: Option<&[u8]>) -> Result<Texture, String> {
        let (internal, format, ty) = formats(kind, channels);
        let gl = &ctx.gl;
        // SAFETY: a texture made, bound to the scratch unit and filled on the current context; data is w x h pixels.
        unsafe {
            let id = gl.create_texture()?;
            let t = Texture { ctx: ctx.clone(), id, target: glow::TEXTURE_2D, w, h, format, ty };
            t.bind_scratch();
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.tex_image_2d(t.target, 0, internal, w as i32, h as i32, 0, format, ty, glow::PixelUnpackData::Slice(data));
            t.filter(glow::LINEAR, glow::LINEAR);
            Ok(t)
        }
    }

    /// A side^3 RGBA texture of bytes: linear, repeating.
    pub fn cube(ctx: &Rc<Context>, side: usize, data: &[u8]) -> Result<Texture, String> {
        assert_eq!(data.len(), side * side * side * 4);
        let gl = &ctx.gl;
        // SAFETY: as new(); data is side^3 pixels of four bytes.
        unsafe {
            let id = gl.create_texture()?;
            let t = Texture { ctx: ctx.clone(), id, target: glow::TEXTURE_3D, w: side, h: side, format: glow::RGBA, ty: glow::UNSIGNED_BYTE };
            t.bind_scratch();
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let n = side as i32;
            gl.tex_image_3d(t.target, 0, glow::RGBA8 as i32, n, n, n, 0, t.format, t.ty, glow::PixelUnpackData::Slice(Some(data)));
            t.filter(glow::LINEAR, glow::LINEAR);
            Ok(t)
        }
    }

    fn bind_scratch(&self) {
        // SAFETY: binds this live texture to the unit no pass reads from.
        unsafe {
            self.ctx.gl.active_texture(glow::TEXTURE0 + self.ctx.scratch_unit);
            self.ctx.gl.bind_texture(self.target, Some(self.id));
        }
    }

    pub fn filter(&self, min: u32, mag: u32) {
        self.bind_scratch();
        // SAFETY: parameters of the texture just bound.
        unsafe {
            self.ctx.gl.tex_parameter_i32(self.target, glow::TEXTURE_MIN_FILTER, min as i32);
            self.ctx.gl.tex_parameter_i32(self.target, glow::TEXTURE_MAG_FILTER, mag as i32);
        }
    }

    /// Outside it: its edge, not itself again.
    pub fn clamp(&self) {
        self.bind_scratch();
        // SAFETY: parameters of the texture just bound.
        unsafe {
            for wrap in [glow::TEXTURE_WRAP_S, glow::TEXTURE_WRAP_T] {
                self.ctx.gl.tex_parameter_i32(self.target, wrap, glow::CLAMP_TO_EDGE as i32);
            }
        }
    }

    /// Over and under it its edge, but to either side itself again: a map of a ball.
    pub fn round(&self) {
        self.bind_scratch();
        // SAFETY: parameters of the texture just bound.
        unsafe {
            self.ctx.gl.tex_parameter_i32(self.target, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);
            self.ctx.gl.tex_parameter_i32(self.target, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        }
    }

    pub fn anisotropy(&self, most: f32) {
        self.bind_scratch();
        // SAFETY: a parameter of the texture just bound, no more than the driver has.
        unsafe {
            let has = self.ctx.gl.get_parameter_f32(glow::MAX_TEXTURE_MAX_ANISOTROPY);
            self.ctx.gl.tex_parameter_f32(self.target, glow::TEXTURE_MAX_ANISOTROPY, most.max(1.0).min(has));
        }
    }

    /// Its smaller copies made from it, and read between them.
    pub fn mipmaps(&self) {
        self.bind_scratch();
        // SAFETY: the texture just bound.
        unsafe {
            self.ctx.gl.tex_parameter_i32(self.target, glow::TEXTURE_BASE_LEVEL, 0);
            self.ctx.gl.tex_parameter_i32(self.target, glow::TEXTURE_MAX_LEVEL, 1000);
            self.ctx.gl.generate_mipmap(self.target);
        }
        self.filter(glow::LINEAR_MIPMAP_LINEAR, glow::LINEAR);
    }

    /// All of it again, tightly packed.
    pub fn write(&self, data: &[u8]) {
        self.bind_scratch();
        // SAFETY: data covers the texture, as new() was given it.
        unsafe {
            self.ctx.gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let whole = glow::PixelUnpackData::Slice(Some(data));
            self.ctx.gl.tex_sub_image_2d(self.target, 0, 0, 0, self.w as i32, self.h as i32, self.format, self.ty, whole);
        }
    }

    /// Bind it where a pass reads it.
    pub fn bind(&self, unit: u32) {
        // SAFETY: a live texture bound to one of the units every GL 3.3 has.
        unsafe {
            self.ctx.gl.active_texture(glow::TEXTURE0 + unit);
            self.ctx.gl.bind_texture(self.target, Some(self.id));
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        // SAFETY: made in new() or cube(), deleted once.
        unsafe { self.ctx.gl.delete_texture(self.id) };
    }
}

/// The RGBA of a framebuffer's first picture, w x h, the top row first.
fn light_of(gl: &glow::Context, fbo: glow::Framebuffer, w: usize, h: usize) -> Vec<[f32; 4]> {
    let mut bytes = vec![0u8; w * h * 16];
    // SAFETY: bytes holds exactly the w x h x 4 floats a tightly packed read gives.
    unsafe {
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.read_buffer(glow::COLOR_ATTACHMENT0);
        gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
        gl.read_pixels(0, 0, w as i32, h as i32, glow::RGBA, glow::FLOAT, glow::PixelPackData::Slice(Some(&mut bytes)));
    }
    let pixel = |p: &[u8]| std::array::from_fn(|c| f32::from_le_bytes([p[c * 4], p[c * 4 + 1], p[c * 4 + 2], p[c * 4 + 3]]));
    bytes.chunks_exact(w * 16).rev().flat_map(|row| row.chunks_exact(16).map(pixel)).collect()
}

/// A texture that can be drawn into.
pub struct Target {
    pub tex: Texture,
    fbo: glow::Framebuffer,
}

impl Target {
    pub fn new(tex: Texture) -> Result<Target, String> {
        let gl = &tex.ctx.gl;
        // SAFETY: a framebuffer made on the current context with the texture as its one colour attachment.
        unsafe {
            let fbo = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex.id), 0);
            gl.draw_buffers(&[glow::COLOR_ATTACHMENT0]);
            let whole = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            let t = Target { tex, fbo };
            if whole { Ok(t) } else { Err(format!("the graphics card cannot draw into a {} x {} picture", t.tex.w, t.tex.h)) }
        }
    }

    /// It made half as large, into `to`.
    pub fn halve(&self, to: &Target) {
        let gl = &self.tex.ctx.gl;
        // SAFETY: two whole framebuffers of this context with one colour each.
        unsafe {
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(self.fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(to.fbo));
            let ([w, h], [tw, th]) = ([self.tex.w, self.tex.h].map(|v| v as i32), [to.tex.w, to.tex.h].map(|v| v as i32));
            gl.blit_framebuffer(0, 0, w, h, 0, 0, tw, th, glow::COLOR_BUFFER_BIT, glow::LINEAR);
        }
    }

    /// What is drawn next goes here, over all of it.
    pub fn draw_into(&self) {
        // SAFETY: a complete framebuffer of this context.
        unsafe {
            self.tex.ctx.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            self.tex.ctx.gl.viewport(0, 0, self.tex.w as i32, self.tex.h as i32);
        }
    }

    /// draw_into(), emptied first: every channel 0.
    pub fn clear(&self) {
        self.draw_into();
        // SAFETY: clears the framebuffer just bound.
        unsafe {
            self.tex.ctx.gl.clear_color(0.0, 0.0, 0.0, 0.0);
            self.tex.ctx.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }

    /// Its RGBA as it is, the top row first. Waits for the card.
    pub fn read_light(&self) -> Vec<[f32; 4]> {
        light_of(&self.tex.ctx.gl, self.fbo, self.tex.w, self.tex.h)
    }

    /// Its RGB, 8 bits each, the first row first. Waits for the card.
    pub fn read(&self) -> Vec<u8> {
        let (w, h) = (self.tex.w, self.tex.h);
        let mut out = vec![0u8; w * h * 3];
        let gl = &self.tex.ctx.gl;
        // SAFETY: out holds exactly the w x h x 3 bytes a tightly packed read gives.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.read_buffer(glow::COLOR_ATTACHMENT0);
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            gl.read_pixels(0, 0, w as i32, h as i32, glow::RGB, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut out)));
        }
        out
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        // SAFETY: made in new(), deleted once, before its texture.
        unsafe { self.tex.ctx.gl.delete_framebuffer(self.fbo) };
    }
}

/// A framebuffer that is not one plain picture: two at once, several looks a pixel, or depth alone (solid.rs).
pub struct Layers {
    ctx: Rc<Context>,
    fbo: glow::Framebuffer,
    size: (i32, i32),
    colors: u32,
    /// what can be read of it, if it has one look a pixel
    pub tex: Vec<Texture>,
    looks: Vec<glow::Texture>,
    depth: Option<glow::Renderbuffer>,
}

impl Layers {
    fn new(ctx: &Rc<Context>, w: usize, h: usize, colors: u32) -> Result<Layers, String> {
        // SAFETY: a framebuffer made and bound on the current context; it is freed with what is made for it.
        unsafe {
            let fbo = ctx.gl.create_framebuffer()?;
            ctx.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            Ok(Layers { ctx: ctx.clone(), fbo, size: (w as i32, h as i32), colors, tex: Vec::new(), looks: Vec::new(), depth: None })
        }
    }

    /// Its parts hung on it: fit to draw into, and to be read from.
    fn whole(self) -> Result<Layers, String> {
        let gl = &self.ctx.gl;
        // SAFETY: the framebuffer new() bound, still the current one.
        let fine = unsafe {
            match self.colors {
                0 => {
                    gl.draw_buffer(glow::NONE);
                    gl.read_buffer(glow::NONE);
                }
                n => gl.draw_buffers(&(0..n).map(|k| glow::COLOR_ATTACHMENT0 + k).collect::<Vec<u32>>()),
            }
            gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE
        };
        if fine { Ok(self) } else { Err(format!("the graphics card cannot draw solid things into a {} x {} picture", self.size.0, self.size.1)) }
    }

    /// Two pictures drawn at once.
    pub fn pair(ctx: &Rc<Context>, w: usize, h: usize) -> Result<Layers, String> {
        Layers::of(ctx, (w, h), &[(4, Kind::Half); 2])
    }

    /// Pictures drawn at once, each of so many channels of a kind.
    pub fn of(ctx: &Rc<Context>, (w, h): (usize, usize), kinds: &[(usize, Kind)]) -> Result<Layers, String> {
        let tex: Vec<_> = kinds.iter().map(|&(channels, kind)| Texture::new(ctx, w, h, channels, kind, None)).collect();
        let mut l = Layers::new(ctx, w, h, kinds.len() as u32)?;
        for (k, t) in tex.into_iter().enumerate() {
            let t = t?;
            t.clamp();
            // SAFETY: a texture of this context hung on the framebuffer just bound.
            unsafe { ctx.gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0 + k as u32, glow::TEXTURE_2D, Some(t.id), 0) };
            l.tex.push(t);
        }
        l.whole()
    }

    /// The same two with this many looks a pixel (or as many as the card has), and a depth: resolve() makes one of them.
    pub fn many(ctx: &Rc<Context>, w: usize, h: usize, looks: i32) -> Result<Layers, String> {
        let mut l = Layers::new(ctx, w, h, 2)?;
        let gl = &ctx.gl;
        // SAFETY: textures and a depth buffer made on the current context and hung on the framebuffer just bound.
        unsafe {
            let looks = looks.min(gl.get_parameter_i32(glow::MAX_SAMPLES));
            for k in 0..2 {
                let id = gl.create_texture()?;
                l.looks.push(id);
                gl.active_texture(glow::TEXTURE0 + ctx.scratch_unit);
                gl.bind_texture(glow::TEXTURE_2D_MULTISAMPLE, Some(id));
                gl.tex_image_2d_multisample(glow::TEXTURE_2D_MULTISAMPLE, looks, glow::RGBA16F as i32, l.size.0, l.size.1, true);
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0 + k, glow::TEXTURE_2D_MULTISAMPLE, Some(id), 0);
            }
            let id = gl.create_renderbuffer()?;
            l.depth = Some(id);
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(id));
            gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, looks, glow::DEPTH_COMPONENT24, l.size.0, l.size.1);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(id));
        }
        l.whole()
    }

    /// One picture of light that has a depth, one look a pixel (field.rs).
    pub fn deep(ctx: &Rc<Context>, w: usize, h: usize) -> Result<Layers, String> {
        let t = Texture::new(ctx, w, h, 4, Kind::Half, None)?;
        t.clamp();
        let (mut l, gl) = (Layers::new(ctx, w, h, 1)?, &ctx.gl);
        // SAFETY: a texture and a depth buffer of the current context hung on the framebuffer just bound.
        unsafe {
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t.id), 0);
            let id = gl.create_renderbuffer()?;
            l.depth = Some(id);
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(id));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, l.size.0, l.size.1);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(id));
        }
        l.tex.push(t);
        l.whole()
    }

    /// A side^2 picture of depth alone. Reading it compares: how much of it lies as deep as this or deeper (sampler2DShadow).
    pub fn depth(ctx: &Rc<Context>, side: usize) -> Result<Layers, String> {
        let gl = &ctx.gl;
        // SAFETY: as Texture::new(), a texture of depths, then hung on a framebuffer of its own.
        unsafe {
            let id = gl.create_texture()?;
            let t = Texture { ctx: ctx.clone(), id, target: glow::TEXTURE_2D, w: side, h: side, format: glow::DEPTH_COMPONENT, ty: glow::FLOAT };
            t.bind_scratch();
            let n = side as i32;
            gl.tex_image_2d(t.target, 0, glow::DEPTH_COMPONENT24 as i32, n, n, 0, t.format, t.ty, glow::PixelUnpackData::Slice(None));
            gl.tex_parameter_i32(t.target, glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE as i32);
            gl.tex_parameter_i32(t.target, glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL as i32);
            t.filter(glow::LINEAR, glow::LINEAR);
            t.clamp();
            let mut l = Layers::new(ctx, side, side, 0)?;
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(id), 0);
            l.tex.push(t);
            l.whole()
        }
    }

    /// What is drawn next goes here, over all of it.
    pub fn draw_into(&self) {
        // SAFETY: a complete framebuffer of this context.
        unsafe {
            self.ctx.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            self.ctx.gl.viewport(0, 0, self.size.0, self.size.1);
        }
    }

    /// The same, emptied first: every channel 0, every depth the farthest.
    pub fn clear(&self) {
        let gl = &self.ctx.gl;
        // SAFETY: binds and clears a complete framebuffer of this context.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.viewport(0, 0, self.size.0, self.size.1);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear_depth_f64(1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }

    /// The first of a pair as it is, the top row first. Waits for the card.
    pub fn read_light(&self) -> Vec<[f32; 4]> {
        light_of(&self.ctx.gl, self.fbo, self.size.0 as usize, self.size.1 as usize)
    }

    /// Rows first .. first + rows of picture k, in the order a shader counts them. Waits for the card.
    pub fn rows(&self, k: u32, first: usize, rows: usize) -> Vec<[f32; 4]> {
        let w = self.size.0 as usize;
        assert!(k < self.colors && first + rows <= self.size.1 as usize);
        let mut out = vec![[0f32; 4]; w * rows];
        let gl = &self.ctx.gl;
        // SAFETY: out holds exactly the w x rows x 4 floats a tightly packed read of these rows gives; what draws here next binds it anew.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.read_buffer(glow::COLOR_ATTACHMENT0 + k);
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            let bytes = std::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<u8>(), out.len() * 16);
            gl.read_pixels(0, first as i32, w as i32, rows as i32, glow::RGBA, glow::FLOAT, glow::PixelPackData::Slice(Some(bytes)));
        }
        out
    }

    /// The first picture's red, 0..255, the first row first. Waits for the card.
    pub fn red(&self) -> Vec<u8> {
        let (w, h) = self.size;
        let mut out = vec![0u8; (w * h) as usize];
        let gl = &self.ctx.gl;
        // SAFETY: out holds exactly the w x h bytes a tightly packed read gives.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.read_buffer(glow::COLOR_ATTACHMENT0);
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            gl.read_pixels(0, 0, w, h, glow::RED, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut out)));
        }
        out
    }

    /// Every pixel's looks averaged into `to`; of pictures with one look a pixel, a copy.
    pub fn resolve(&self, to: &Layers) {
        let ((w, h), gl) = (self.size, &self.ctx.gl);
        // SAFETY: two complete framebuffers of one size with the same colours; `to` is only ever drawn into here.
        unsafe {
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(self.fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(to.fbo));
            for k in (0..self.colors).map(|k| glow::COLOR_ATTACHMENT0 + k) {
                gl.read_buffer(k);
                gl.draw_buffer(k);
                gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
            }
            if self.looks.is_empty() {
                // both are drawn into again
                let all: Vec<u32> = (0..self.colors).map(|k| glow::COLOR_ATTACHMENT0 + k).collect();
                gl.draw_buffers(&all);
            }
        }
    }
}

impl Drop for Layers {
    fn drop(&mut self) {
        // SAFETY: made in new() and many(), deleted once.
        unsafe {
            self.ctx.gl.delete_framebuffer(self.fbo);
            self.looks.iter().for_each(|t| self.ctx.gl.delete_texture(*t));
            if let Some(d) = self.depth {
                self.ctx.gl.delete_renderbuffer(d);
            }
        }
    }
}

/// Vertices on the card, a few vec4s each: a_0, a_1 ... in the shader.
pub struct Mesh {
    ctx: Rc<Context>,
    buffer: glow::Buffer,
    /// one for each program that draws them
    arrays: Vec<glow::VertexArray>,
    pub count: i32,
}

impl Mesh {
    /// each: vec4s a vertex. A program that does not use one of them steps over it (the compiler took it out).
    pub fn new(ctx: &Rc<Context>, vertices: &[f32], each: usize, programs: &[&Program]) -> Result<Mesh, String> {
        let gl = &ctx.gl;
        let bytes: Vec<u8> = vertices.iter().flat_map(|v| v.to_le_bytes()).collect();
        // SAFETY: a buffer filled with all of bytes, and vertex arrays that read it within its bounds.
        unsafe {
            let mut m = Mesh { ctx: ctx.clone(), buffer: gl.create_buffer()?, arrays: Vec::new(), count: (vertices.len() / (4 * each)) as i32 };
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(m.buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STATIC_DRAW);
            for p in programs {
                let array = gl.create_vertex_array()?;
                m.arrays.push(array);
                gl.bind_vertex_array(Some(array));
                for k in 0..each {
                    if let Some(at) = gl.get_attrib_location(p.id, &format!("a_{k}")) {
                        gl.enable_vertex_attrib_array(at);
                        gl.vertex_attrib_pointer_f32(at, 4, glow::FLOAT, false, 16 * each as i32, 16 * k as i32);
                    }
                }
            }
            Ok(m)
        }
    }

    /// Draws vertices first .. first + count with program k of new()'s, which is selected.
    pub fn draw(&self, k: usize, mode: u32, first: i32, count: i32) {
        // SAFETY: a vertex array of this context; the range is the caller's, within count.
        unsafe {
            self.ctx.gl.bind_vertex_array(Some(self.arrays[k]));
            self.ctx.gl.draw_arrays(mode, first, count);
        }
    }

    /// What program k of new()'s (Program::asked, selected) says of every vertex, `each` numbers a vertex. Waits for the card.
    pub fn ask(&self, k: usize, each: usize) -> Result<Vec<f32>, String> {
        said_of(&self.ctx.gl, self.count as usize * each, || self.draw(k, glow::POINTS, 0, self.count))
    }
}

/// Models on the card, and where their copies are (core::models).
pub struct Models {
    ctx: Rc<Context>,
    array: glow::VertexArray,
    points: glow::Buffer,
    triangles: glow::Buffer,
    copies: glow::Buffer,
    /// of each shape the number of its first point, and where each fineness begins in the list of triangles (bytes) and how long it is
    shapes: Vec<(i32, Vec<(i32, i32)>)>,
}

impl Models {
    pub fn new(ctx: &Rc<Context>, shapes: &[Shape]) -> Result<Models, String> {
        let gl = &ctx.gl;
        let (mut points, mut triangles, mut told) = (Vec::<[f32; 6]>::new(), Vec::<u32>::new(), Vec::new());
        for shape in shapes {
            let first = points.len() as i32;
            points.extend(&shape.points);
            let mut levels = Vec::new();
            for level in &shape.levels {
                assert!(level.iter().all(|&k| (k as usize) < shape.points.len()), "a triangle has a point that is not there");
                levels.push((4 * triangles.len() as i32, level.len() as i32));
                triangles.extend(level);
            }
            told.push((first, levels));
        }
        let points: Vec<u8> = points.as_flattened().iter().flat_map(|c| c.to_le_bytes()).collect();
        let triangles: Vec<u8> = triangles.iter().flat_map(|k| k.to_le_bytes()).collect();
        // SAFETY: buffers filled with all of the bytes, and a vertex array that reads them within their bounds: each triangle's points are there (above).
        unsafe {
            let array = gl.create_vertex_array()?;
            let m = Models { ctx: ctx.clone(), array, points: gl.create_buffer()?, triangles: gl.create_buffer()?, copies: gl.create_buffer()?, shapes: told };
            gl.bind_vertex_array(Some(array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(m.points));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &points, glow::STATIC_DRAW);
            for at in 0..2 {
                gl.enable_vertex_attrib_array(at);
                gl.vertex_attrib_pointer_f32(at, 3, glow::FLOAT, false, 24, 12 * at as i32);
            }
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(m.triangles));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &triangles, glow::STATIC_DRAW);
            for at in 2..4 {
                gl.enable_vertex_attrib_array(at);
                gl.vertex_attrib_divisor(at, 1);
            }
            gl.bind_vertex_array(None);
            Ok(m)
        }
    }

    /// Where the copies are.
    pub fn place(&self, copies: &[Copy]) {
        let bytes: Vec<u8> = copies.as_flattened().iter().flat_map(|c| c.to_le_bytes()).collect();
        // SAFETY: a buffer of this context, filled anew.
        unsafe {
            self.ctx.gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.copies));
            self.ctx.gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STREAM_DRAW);
        }
    }

    /// Draws copies that place() was told of with the program selected: their outsides only.
    pub fn draw(&self, batches: &[Batch]) {
        let gl = &self.ctx.gl;
        // SAFETY: the vertex array of new(); every batch lies within the copies placed last. State of this context, put back.
        unsafe {
            gl.bind_vertex_array(Some(self.array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.copies));
            // What a camera has to its right is y when it looks along x with z up (models::Eye): a mirror image of OpenGL's own way.
            gl.cull_face(glow::FRONT);
            gl.enable(glow::CULL_FACE);
            for b in batches {
                let (first, levels) = &self.shapes[b.shape];
                let (from, count) = levels[b.level];
                // OpenGL 3.3 has no way to say which copy is the first, so the list is read from there on.
                for at in 0..2 {
                    gl.vertex_attrib_pointer_f32(2 + at, 4, glow::FLOAT, false, 32, (32 * b.copies.start) as i32 + 16 * at as i32);
                }
                gl.draw_elements_instanced_base_vertex(glow::TRIANGLES, count, glow::UNSIGNED_INT, from, b.copies.len() as i32, *first);
            }
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(None);
        }
    }
}

impl Drop for Models {
    fn drop(&mut self) {
        // SAFETY: made in new(), deleted once.
        unsafe {
            self.ctx.gl.delete_vertex_array(self.array);
            [self.points, self.triangles, self.copies].into_iter().for_each(|b| self.ctx.gl.delete_buffer(b));
        }
    }
}

/// The numbers that the vertices `draw` draws say of themselves, so many in all, with nothing drawn. Waits for the card.
fn said_of(gl: &glow::Context, numbers: usize, draw: impl FnOnce()) -> Result<Vec<f32>, String> {
    let mut out = vec![0f32; numbers];
    // SAFETY: a buffer of exactly the bytes the vertices give, written with nothing drawn and read back whole into as many floats, then freed.
    unsafe {
        let buffer = gl.create_buffer()?;
        gl.bind_buffer_base(glow::TRANSFORM_FEEDBACK_BUFFER, 0, Some(buffer));
        gl.buffer_data_size(glow::TRANSFORM_FEEDBACK_BUFFER, numbers as i32 * 4, glow::STREAM_READ);
        gl.enable(glow::RASTERIZER_DISCARD);
        gl.begin_transform_feedback(glow::POINTS);
        draw();
        gl.end_transform_feedback();
        gl.disable(glow::RASTERIZER_DISCARD);
        gl.get_buffer_sub_data(glow::TRANSFORM_FEEDBACK_BUFFER, 0, std::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<u8>(), numbers * 4));
        gl.delete_buffer(buffer);
    }
    Ok(out)
}

impl Drop for Mesh {
    fn drop(&mut self) {
        // SAFETY: made in new(), deleted once.
        unsafe {
            self.arrays.iter().for_each(|a| self.ctx.gl.delete_vertex_array(*a));
            self.ctx.gl.delete_buffer(self.buffer);
        }
    }
}

struct Uniform {
    at: glow::UniformLocation,
    ty: u32,
    /// how many the compiler kept of an array (1: not one)
    len: usize,
}

/// A linked program and its uniforms by name. A name the compiler took out is skipped silently, as gl._set does.
pub struct Program {
    ctx: Rc<Context>,
    id: glow::Program,
    vao: glow::VertexArray,
    uniforms: HashMap<String, Uniform>,
    floats: RefCell<Vec<f32>>,
}

impl Program {
    pub fn new(ctx: &Rc<Context>, vertex: &str, fragment: &str) -> Result<Program, String> {
        Program::built(ctx, &[(glow::VERTEX_SHADER, "vertex_shader", vertex), (glow::FRAGMENT_SHADER, "fragment_shader", fragment)], &[])
    }

    /// With a stage between the two that makes of each point what is drawn.
    pub fn expanding(ctx: &Rc<Context>, vertex: &str, geometry: &str, fragment: &str) -> Result<Program, String> {
        let stages = [
            (glow::VERTEX_SHADER, "vertex_shader", vertex),
            (glow::GEOMETRY_SHADER, "geometry_shader", geometry),
            (glow::FRAGMENT_SHADER, "fragment_shader", fragment),
        ];
        Program::built(ctx, &stages, &[])
    }

    /// A vertex stage alone, which draws nothing: Mesh::ask has what it says in the outputs `said`.
    pub fn asked(ctx: &Rc<Context>, vertex: &str, said: &[&str]) -> Result<Program, String> {
        Program::built(ctx, &[(glow::VERTEX_SHADER, "vertex_shader", vertex)], said)
    }

    fn built(ctx: &Rc<Context>, stages: &[(u32, &str, &str)], said: &[&str]) -> Result<Program, String> {
        let gl = &ctx.gl;
        // SAFETY: shaders and a program made, compiled and linked on the current context, each step checked.
        unsafe {
            let id = gl.create_program()?;
            let vao = gl.create_vertex_array()?;
            let mut p = Program { ctx: ctx.clone(), id, vao, uniforms: HashMap::new(), floats: RefCell::default() };
            let mut parts = Vec::new();
            let mut wrong = None;
            for &(kind, name, text) in stages {
                let s = gl.create_shader(kind)?;
                gl.shader_source(s, text);
                gl.compile_shader(s);
                if wrong.is_none() && !gl.get_shader_compile_status(s) {
                    wrong = Some(format!("{name}\n{}", gl.get_shader_info_log(s).trim_end()));
                }
                gl.attach_shader(id, s);
                parts.push(s);
            }
            if !said.is_empty() {
                gl.transform_feedback_varyings(id, said, glow::INTERLEAVED_ATTRIBS);
            }
            if wrong.is_none() {
                gl.link_program(id);
                if !gl.get_program_link_status(id) {
                    wrong = Some(gl.get_program_info_log(id).trim_end().to_owned());
                }
            }
            for s in parts {
                gl.detach_shader(id, s);
                gl.delete_shader(s);
            }
            if let Some(e) = wrong {
                return Err(e);
            }
            for k in 0..gl.get_active_uniforms(id) {
                if let Some(u) = gl.get_active_uniform(id, k)
                    && let Some(at) = gl.get_uniform_location(id, &u.name)
                {
                    p.uniforms.insert(u.name.trim_end_matches("[0]").to_owned(), Uniform { at, ty: u.utype, len: u.size as usize });
                }
            }
            Ok(p)
        }
    }

    /// What a program made by asked(), selected, says of the vertices first .. first + count, which have nothing but their number: `each` numbers a
    /// vertex. Waits for the card.
    pub fn ask(&self, first: i32, count: i32, each: usize) -> Result<Vec<f32>, String> {
        said_of(&self.ctx.gl, count as usize * each, || self.draw(glow::POINTS, first, count))
    }

    pub fn has(&self, name: &str) -> bool {
        self.uniforms.contains_key(name)
    }

    /// Current for what is set and drawn next.
    pub fn select(&self) {
        // SAFETY: a linked program of this context.
        unsafe { self.ctx.gl.use_program(Some(self.id)) };
    }

    /// One uniform of the program selected: a number, or a vector's.
    pub fn set(&self, name: &str, v: &[f64]) {
        let Some(u) = self.uniforms.get(name) else { return };
        let gl = &self.ctx.gl;
        let at = Some(&u.at);
        // SAFETY: the location belongs to the selected program, and each call matches the uniform's type.
        unsafe {
            match u.ty {
                glow::FLOAT => gl.uniform_1_f32(at, v[0] as f32),
                glow::FLOAT_VEC2 => gl.uniform_2_f32(at, v[0] as f32, v[1] as f32),
                glow::FLOAT_VEC3 => gl.uniform_3_f32(at, v[0] as f32, v[1] as f32, v[2] as f32),
                glow::FLOAT_VEC4 => gl.uniform_4_f32(at, v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32),
                _ => gl.uniform_1_i32(at, v[0] as i32),
            }
        }
    }

    /// An array uniform of the program selected, a row a vector, cut to what the compiler kept of it.
    pub fn write<const N: usize>(&self, name: &str, rows: &[[f32; N]]) {
        let Some(u) = self.uniforms.get(name) else { return };
        let gl = &self.ctx.gl;
        let mut v = self.floats.borrow_mut();
        v.clear();
        v.extend(rows.iter().take(u.len).flatten());
        // SAFETY: the location belongs to the selected program; at most as many vectors as the array holds.
        unsafe {
            match N {
                1 => gl.uniform_1_f32_slice(Some(&u.at), &v),
                2 => gl.uniform_2_f32_slice(Some(&u.at), &v),
                3 => gl.uniform_3_f32_slice(Some(&u.at), &v),
                _ => gl.uniform_4_f32_slice(Some(&u.at), &v),
            }
        }
    }

    /// Draws vertices first .. first + count of the program selected (they come from gl_VertexID alone).
    pub fn draw(&self, mode: u32, first: i32, count: i32) {
        // SAFETY: a vertex array of this context without attributes.
        unsafe {
            self.ctx.gl.bind_vertex_array(Some(self.vao));
            self.ctx.gl.draw_arrays(mode, first, count);
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // SAFETY: made in new(), deleted once.
        unsafe {
            self.ctx.gl.delete_vertex_array(self.vao);
            self.ctx.gl.delete_program(self.id);
        }
    }
}
