//! The GL objects the engine draws with, as moderngl makes and sets them (textures, framebuffers with one colour, programs
//! with an empty vertex array). Each frees itself; all live on the thread of their context.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use glow::HasContext;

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
}

fn formats(kind: Kind, channels: usize) -> (i32, u32, u32) {
    let base = [glow::RED, glow::RG, glow::RGB, glow::RGBA][channels - 1];
    let (sized, ty) = match kind {
        Kind::Byte => ([glow::R8, glow::RG8, glow::RGB8, glow::RGBA8], glow::UNSIGNED_BYTE),
        Kind::Half => ([glow::R16F, glow::RG16F, glow::RGB16F, glow::RGBA16F], glow::HALF_FLOAT),
        Kind::Float => ([glow::R32F, glow::RG32F, glow::RGB32F, glow::RGBA32F], glow::FLOAT),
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
        let (w, h) = (self.tex.w, self.tex.h);
        let mut bytes = vec![0u8; w * h * 16];
        let gl = &self.tex.ctx.gl;
        // SAFETY: bytes holds exactly the w x h x 4 floats a tightly packed read gives.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.read_buffer(glow::COLOR_ATTACHMENT0);
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            gl.read_pixels(0, 0, w as i32, h as i32, glow::RGBA, glow::FLOAT, glow::PixelPackData::Slice(Some(&mut bytes)));
        }
        let pixel = |p: &[u8]| std::array::from_fn(|c| f32::from_le_bytes([p[c * 4], p[c * 4 + 1], p[c * 4 + 2], p[c * 4 + 3]]));
        bytes.chunks_exact(w * 16).rev().flat_map(|row| row.chunks_exact(16).map(pixel)).collect()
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
        let gl = &ctx.gl;
        // SAFETY: shaders and a program made, compiled and linked on the current context, each step checked.
        unsafe {
            let id = gl.create_program()?;
            let vao = gl.create_vertex_array()?;
            let mut p = Program { ctx: ctx.clone(), id, vao, uniforms: HashMap::new(), floats: RefCell::default() };
            let mut parts = Vec::new();
            let mut wrong = None;
            for (kind, name, text) in [(glow::VERTEX_SHADER, "vertex_shader", vertex), (glow::FRAGMENT_SHADER, "fragment_shader", fragment)] {
                let s = gl.create_shader(kind)?;
                gl.shader_source(s, text);
                gl.compile_shader(s);
                if wrong.is_none() && !gl.get_shader_compile_status(s) {
                    wrong = Some(format!("{name}\n{}", gl.get_shader_info_log(s).trim_end()));
                }
                gl.attach_shader(id, s);
                parts.push(s);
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
