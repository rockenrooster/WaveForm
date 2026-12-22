//! The finished frames, on their way to the encoder while the next ones are drawn. Read as they were made (Engine::frame), each frame
//! kept the card waiting while its RGB was copied, and ffmpeg then turned it into the encoder's NV12 on one processor core, 21 ms of its
//! time a frame at 1440p. Here the card makes the NV12 itself, half the bytes, and copies it out beside the drawing: it is collected
//! LATE frames after it was drawn, when it is there.

use std::rc::Rc;

use glow::HasContext;

use crate::context::Context;
use crate::engine::Engine;
use crate::gl::{Kind, Program, Target, Texture};
use crate::shaders::{FULL, vert};

/// How many frames behind the drawing one is collected. Two let the card draw and copy at once; more only take memory.
const LATE: usize = 2;

/// The picture (its first row the top one) as NV12, four of its bytes to a pixel of a target a quarter as wide and half as high again: the
/// luma's rows, then the chroma's, Cb and Cr in turn. BT.709, 16 to 235 and 240: what ffmpeg's scale makes of the RGB with the encoder's own
/// flags (media::encode), its chroma filter too, measured from its answer to one bright row and one bright column (2026-12-22): the two
/// pixels beside each other averaged, eight rows weighed by a bicubic of twice the size.
const TO_NV12: &str = "#version 330 core
uniform sampler2D u_out;
uniform vec2 u_size;
out vec4 o;
const vec3 K = vec3(0.2126, 0.7152, 0.0722);
const float ROWS[4] = float[4](0.435938, 0.120313, -0.042188, -0.014063);
vec3 at(int x, int y){ return texelFetch(u_out, ivec2(x, clamp(y, 0, int(u_size.y) - 1)), 0).rgb; }
float luma(int x, int y){ return (16.0 + 219.0 * dot(at(x, y), K)) / 255.0; }
vec2 chroma(int x, int y){
    vec3 c = vec3(0.0);
    for (int k = 0; k < 4; k++) c += 0.5 * ROWS[k] * (at(x, y - k) + at(x + 1, y - k) + at(x, y + 1 + k) + at(x + 1, y + 1 + k));
    float l = dot(c, K);
    return (128.0 + 224.0 * vec2((c.b - l) / 1.8556, (c.r - l) / 1.5748)) / 255.0;
}
void main(){
    ivec2 p = ivec2(gl_FragCoord.xy);
    int x = 4 * p.x, h = int(u_size.y);
    if (p.y < h) o = vec4(luma(x, p.y), luma(x + 1, p.y), luma(x + 2, p.y), luma(x + 3, p.y));
    else o = vec4(chroma(x, 2 * (p.y - h)), chroma(x + 2, 2 * (p.y - h)));
}";

/// The picture's pixels at a small grid's places, as they are: what the flash check measures.
const TO_THUMB: &str = "#version 330 core
uniform sampler2D u_out;
uniform vec2 u_size, u_small;
out vec4 o;
void main(){
    ivec2 p = ivec2(gl_FragCoord.xy), size = ivec2(u_size), small = ivec2(u_small);
    o = vec4(texelFetch(u_out, p * size / small, 0).rgb, 1.0);
}";

/// A frame as it is handed on.
pub struct Frame {
    /// w x h x 3 / 2 bytes
    pub nv12: Vec<u8>,
    /// the small copy's pixels, the top row first
    pub thumb: Vec<[u8; 3]>,
}

/// A buffer on the card a picture is copied into while the card goes on.
struct Copy {
    ctx: Rc<Context>,
    id: glow::Buffer,
    bytes: usize,
}

impl Copy {
    fn new(ctx: &Rc<Context>, bytes: usize) -> Result<Copy, String> {
        let gl = &ctx.gl;
        // SAFETY: a buffer made and sized on the current context.
        unsafe {
            let id = gl.create_buffer()?;
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(id));
            gl.buffer_data_size(glow::PIXEL_PACK_BUFFER, bytes as i32, glow::STREAM_READ);
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
            Ok(Copy { ctx: ctx.clone(), id, bytes })
        }
    }

    /// The target just drawn into, RGBA bytes, copied here when the card comes to it.
    fn take(&self, from: &Target) {
        let gl = &self.ctx.gl;
        let (w, h) = (from.tex.w as i32, from.tex.h as i32);
        // SAFETY: the bound buffer holds the w x h x 4 bytes read; draw_into() has bound the framebuffer, whose one picture is read.
        unsafe {
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(self.id));
            gl.read_buffer(glow::COLOR_ATTACHMENT0);
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::BufferOffset(0));
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
        }
    }

    /// What was copied here last. Waits for it when it is not there yet.
    fn read(&self, use_it: impl FnOnce(&[u8])) -> Result<(), String> {
        let gl = &self.ctx.gl;
        // SAFETY: the whole buffer mapped for reading, read while it is, and let go before the context is used again.
        unsafe {
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(self.id));
            let at = gl.map_buffer_range(glow::PIXEL_PACK_BUFFER, 0, self.bytes as i32, glow::MAP_READ_BIT);
            let there = !at.is_null();
            if there {
                use_it(std::slice::from_raw_parts(at, self.bytes));
                gl.unmap_buffer(glow::PIXEL_PACK_BUFFER);
            }
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
            if there { Ok(()) } else { Err("the graphics card did not give a frame back".into()) }
        }
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        // SAFETY: made in new(), deleted once.
        unsafe { self.ctx.gl.delete_buffer(self.id) };
    }
}

pub struct Handover {
    to_nv12: Program,
    to_thumb: Program,
    nv12: Target,
    thumb: Target,
    slots: Vec<(Copy, Copy)>,
    sent: usize,
    taken: usize,
}

impl Handover {
    /// A frame of this size can be handed over so: its rows are whole pixels of the NV12 target, and it has half as many chroma rows.
    pub fn fits(w: usize, h: usize) -> bool {
        w.is_multiple_of(4) && h.is_multiple_of(2)
    }

    /// For this engine's frames. small: the thumbnail's size.
    pub fn new(eng: &Engine, small: (usize, usize)) -> Result<Handover, String> {
        assert!(Handover::fits(eng.w, eng.h), "{} x {} is no size for NV12 here", eng.w, eng.h);
        let ctx = &eng.ctx;
        let program = |name: &str, src: &str| -> Result<Program, String> {
            let p = Program::new(ctx, &vert(), src).map_err(|e| format!("{name} failed to compile:\n{e}"))?;
            p.select();
            p.set("u_out", &[0.0]);
            p.set("u_size", &[eng.w as f64, eng.h as f64]);
            p.set("u_small", &[small.0 as f64, small.1 as f64]);
            Ok(p)
        };
        let target = |w: usize, h: usize| Target::new(Texture::new(ctx, w, h, 4, Kind::Byte, None)?);
        let (nv12, thumb) = (target(eng.w / 4, eng.h * 3 / 2)?, target(small.0, small.1)?);
        let copy = |t: &Target| Copy::new(ctx, t.tex.w * t.tex.h * 4);
        let slots = (0..=LATE).map(|_| Ok((copy(&nv12)?, copy(&thumb)?))).collect::<Result<_, String>>()?;
        Ok(Handover { to_nv12: program("to_nv12", TO_NV12)?, to_thumb: program("to_thumb", TO_THUMB)?, nv12, thumb, slots, sent: 0, taken: 0 })
    }

    /// The frame the engine has just drawn (Engine::draw_frame) goes on its way; the one drawn LATE frames before it comes back, once
    /// there is one. into: a buffer to put it in, whatever it holds.
    pub fn send(&mut self, eng: &Engine, into: Vec<u8>) -> Result<Option<Frame>, String> {
        let (nv12, thumb) = &self.slots[self.sent % self.slots.len()];
        eng.shown().bind(0);
        for (p, t, copy) in [(&self.to_nv12, &self.nv12, nv12), (&self.to_thumb, &self.thumb, thumb)] {
            t.draw_into();
            p.select();
            p.draw(glow::TRIANGLES, 0, FULL);
            copy.take(t);
        }
        // SAFETY: hands the commands so far to the card: it starts on the copy now, not when the next frame is drawn.
        unsafe { eng.ctx.gl.flush() };
        self.sent += 1;
        if self.sent - self.taken > LATE { self.collect(into) } else { Ok(None) }
    }

    /// The oldest frame still on its way, for the end of the song; None: all have come back.
    pub fn collect(&mut self, mut into: Vec<u8>) -> Result<Option<Frame>, String> {
        if self.taken == self.sent {
            return Ok(None);
        }
        let (nv12, small) = &self.slots[self.taken % self.slots.len()];
        into.clear();
        nv12.read(|b| into.extend_from_slice(b))?;
        let mut thumb = Vec::new();
        small.read(|b| thumb = b.chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect())?;
        self.taken += 1;
        Ok(Some(Frame { nv12: into, thumb }))
    }
}
