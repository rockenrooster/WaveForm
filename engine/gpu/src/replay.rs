//! Replays one frame's GL calls as `tools/parity/dump.py gpu` recorded them from the Python engine: the same textures,
//! programs, uniforms (their very bytes), bindings, blending and draws, on this crate's own context. What comes back is
//! the frame the Rust GPU stage makes from Python's inputs (docs/RUST_PORT_PLAN.md 4.3: a GPU difference is told apart
//! from an analysis difference).

use std::collections::HashMap;
use std::path::Path;

use glow::HasContext;
use serde_json::Value;

use crate::context::Context;
use crate::shaders;

struct Tex {
    tex: glow::Texture,
    target: u32,
    w: i32,
    h: i32,
    format: u32,
    ty: u32,
}

struct Prog {
    prog: glow::Program,
    vao: glow::VertexArray,
    /// name (arrays without their "[0]") -> (location, GL type)
    uniforms: HashMap<String, (glow::UniformLocation, u32)>,
}

/// What a replay gave, beside what Python read back for the same frame.
pub struct Outcome {
    pub look: String,
    pub w: usize,
    pub h: usize,
    pub rust: Vec<u8>,
    pub python: Vec<u8>,
    /// Programs whose source, as this crate puts it together, is not the text Python compiled.
    pub source_mismatch: Vec<String>,
    pub gl: String,
    /// Milliseconds: compiling the programs; making and filling the textures; the frame's calls up to its read-back.
    pub compile_ms: f64,
    pub textures_ms: f64,
    pub frame_ms: f64,
}

fn format_of(dtype: &str, comps: u64) -> Result<(i32, u32, u32), String> {
    let (formats, ty): ([u32; 4], u32) = match dtype {
        "f1" => ([glow::R8, glow::RG8, glow::RGB8, glow::RGBA8], glow::UNSIGNED_BYTE),
        "f2" => ([glow::R16F, glow::RG16F, glow::RGB16F, glow::RGBA16F], glow::HALF_FLOAT),
        "f4" => ([glow::R32F, glow::RG32F, glow::RGB32F, glow::RGBA32F], glow::FLOAT),
        _ => return Err(format!("texture dtype {dtype} is not one the engine uses")),
    };
    let base = [glow::RED, glow::RG, glow::RGB, glow::RGBA];
    let k = (comps as usize).checked_sub(1).filter(|k| *k < 4).ok_or_else(|| format!("{comps} components"))?;
    Ok((formats[k] as i32, base[k], ty))
}

fn num(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| v.as_f64().unwrap_or(0.0) as i64)
}

fn hex(s: &str) -> Result<Vec<u8>, String> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| format!("uniform bytes {s}: {e}"))).collect()
}

/// The `"particles"` of a scene's meta comment (`/* meta {...} */`), 0 when it has none: enough to put its source together.
fn meta_particles(src: &str) -> u64 {
    let mut from = 0;
    while let Some(k) = src[from..].find("/*") {
        let at = from + k + 2;
        let rest = src[at..].trim_start();
        if let Some(body) = rest.strip_prefix("meta")
            && let Some(end) = body.find("*/")
        {
            return serde_json::from_str::<Value>(body[..end].trim()).ok().and_then(|m| m.get("particles").and_then(Value::as_u64)).unwrap_or(0);
        }
        from = at;
    }
    0
}

/// Replay the dump in `dir` (one look: index.json and its .bin files) on `ctx`. `root` is the project folder (for
/// `shaders\`), to check that this crate puts each program's text together as Python did.
pub fn replay(ctx: &Context, dir: &Path, root: &Path) -> Result<Outcome, String> {
    replay_n(ctx, dir, root, 1)
}

/// `replay`, the frame's calls made `runs` times over (the first one's frame is the one compared): `frame_ms` is then
/// the median of the runs after the first, when the driver's work on a program's first draw is done.
pub fn replay_n(ctx: &Context, dir: &Path, root: &Path, runs: usize) -> Result<Outcome, String> {
    let index: Value = serde_json::from_slice(&std::fs::read(dir.join("index.json")).map_err(|e| format!("{}: {e}", dir.display()))?)
        .map_err(|e| format!("index.json: {e}"))?;
    let blob = |name: &str| std::fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"));
    let gl = &ctx.gl;
    let res = index["res"].as_array().ok_or("index: res")?;
    let (w, h) = (num(&res[0]) as usize, num(&res[1]) as usize);

    // Programs: compiled from the very text Python compiled; this crate's own assembly is compared with it.
    let t_compile = std::time::Instant::now();
    let mut source_mismatch = Vec::new();
    let common = shaders::read_text(&root.join("shaders/lib/common.glsl"))?;
    let mut progs: HashMap<String, Prog> = HashMap::new();
    for (name, p) in index["programs"].as_object().ok_or("index: programs")? {
        let (vs, fs) = (p["vertex"].as_str().ok_or("vertex")?, p["fragment"].as_str().ok_or("fragment")?);
        let ours = match name.as_str() {
            "down" | "up" | "comp" => {
                let file = if name == "comp" {
                    "composite.glsl"
                } else if name == "down" {
                    "down.glsl"
                } else {
                    "up.glsl"
                };
                (shaders::vert(), shaders::read_text(&root.join("shaders/post").join(file))?)
            }
            scene => {
                let src = shaders::read_text(&root.join("shaders/scenes").join(format!("{scene}.glsl")))?;
                shaders::scene_sources(&common, &src, meta_particles(&src) > 0, false)
            }
        };
        if ours.0 != vs || ours.1 != fs {
            source_mismatch.push(name.clone());
        }
        // SAFETY: GL calls on the current context with objects made here.
        unsafe {
            let prog = gl.create_program()?;
            let mut shaders_made = Vec::new();
            for (kind, text) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
                let s = gl.create_shader(kind)?;
                gl.shader_source(s, text);
                gl.compile_shader(s);
                if !gl.get_shader_compile_status(s) {
                    return Err(format!("{name}: {}", gl.get_shader_info_log(s)));
                }
                gl.attach_shader(prog, s);
                shaders_made.push(s);
            }
            gl.link_program(prog);
            if !gl.get_program_link_status(prog) {
                return Err(format!("{name}: {}", gl.get_program_info_log(prog)));
            }
            for s in shaders_made {
                gl.detach_shader(prog, s);
                gl.delete_shader(s);
            }
            let mut uniforms = HashMap::new();
            for k in 0..gl.get_active_uniforms(prog) {
                if let Some(u) = gl.get_active_uniform(prog, k) {
                    let base = u.name.trim_end_matches("[0]").to_owned();
                    if let Some(loc) = gl.get_uniform_location(prog, &u.name) {
                        uniforms.insert(base, (loc, u.utype));
                    }
                }
            }
            let vao = gl.create_vertex_array()?;
            progs.insert(name.clone(), Prog { prog, vao, uniforms });
        }
    }

    let set_uniform = |prog: &str, name: &str, bytes: &[u8]| -> Result<(), String> {
        let p = progs.get(prog).ok_or_else(|| format!("no program {prog}"))?;
        let Some((loc, ty)) = p.uniforms.get(name) else { return Err(format!("{prog}: no active uniform {name}")) };
        let f: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let i: Vec<i32> = bytes.chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        // SAFETY: the program is linked and current while its uniforms are set.
        unsafe {
            gl.use_program(Some(p.prog));
            match *ty {
                glow::FLOAT => gl.uniform_1_f32_slice(Some(loc), &f),
                glow::FLOAT_VEC2 => gl.uniform_2_f32_slice(Some(loc), &f),
                glow::FLOAT_VEC3 => gl.uniform_3_f32_slice(Some(loc), &f),
                glow::FLOAT_VEC4 => gl.uniform_4_f32_slice(Some(loc), &f),
                glow::INT | glow::BOOL | glow::SAMPLER_2D | glow::SAMPLER_3D => gl.uniform_1_i32_slice(Some(loc), &i),
                t => return Err(format!("{prog}: uniform {name} has a type the engine does not use ({t:#x})")),
            }
        }
        Ok(())
    };
    for (prog, state) in index["uniforms"].as_object().ok_or("index: uniforms")? {
        for (name, bytes) in state.as_object().ok_or("uniform state")? {
            set_uniform(prog, name, &hex(bytes.as_str().ok_or("uniform bytes")?)?)?;
        }
    }

    let compile_ms = t_compile.elapsed().as_secs_f64() * 1000.0;
    // Textures, as Python made them, with what they held before the frame.
    let t_textures = std::time::Instant::now();
    let mut texs: HashMap<String, Tex> = HashMap::new();
    for (name, t) in index["textures"].as_object().ok_or("index: textures")? {
        let size: Vec<i32> = t["size"].as_array().ok_or("size")?.iter().map(|v| num(v) as i32).collect();
        let (internal, format, ty) = format_of(t["dtype"].as_str().ok_or("dtype")?, t["components"].as_u64().ok_or("components")?)?;
        let data = match t.get("file").and_then(Value::as_str) {
            Some(f) => Some(blob(f)?),
            None => None,
        };
        let filter: Vec<i32> = t["filter"].as_array().ok_or("filter")?.iter().map(|v| num(v) as i32).collect();
        let repeat: Vec<bool> = t["repeat"].as_array().ok_or("repeat")?.iter().map(|v| v.as_bool().unwrap_or(true)).collect();
        let target = if size.len() == 3 { glow::TEXTURE_3D } else { glow::TEXTURE_2D };
        // SAFETY: a texture made, bound to the scratch unit and filled on the current context.
        unsafe {
            let tex = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0 + ctx.scratch_unit);
            gl.bind_texture(target, Some(tex));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let pixels = glow::PixelUnpackData::Slice(data.as_deref());
            if target == glow::TEXTURE_3D {
                gl.tex_image_3d(target, 0, internal, size[0], size[1], size[2], 0, format, ty, pixels);
            } else {
                gl.tex_image_2d(target, 0, internal, size[0], size[1], 0, format, ty, pixels);
            }
            if data.is_some() && t["mipmapped"].as_bool() == Some(true) {
                gl.tex_parameter_i32(target, glow::TEXTURE_BASE_LEVEL, 0);
                gl.tex_parameter_i32(target, glow::TEXTURE_MAX_LEVEL, 1000);
                gl.generate_mipmap(target);
            }
            gl.tex_parameter_i32(target, glow::TEXTURE_MIN_FILTER, filter[0]);
            gl.tex_parameter_i32(target, glow::TEXTURE_MAG_FILTER, filter[1]);
            for (k, wrap) in [glow::TEXTURE_WRAP_S, glow::TEXTURE_WRAP_T, glow::TEXTURE_WRAP_R].into_iter().enumerate().take(repeat.len()) {
                gl.tex_parameter_i32(target, wrap, if repeat[k] { glow::REPEAT as i32 } else { glow::CLAMP_TO_EDGE as i32 });
            }
            texs.insert(name.clone(), Tex { tex, target, w: size[0], h: size[1], format, ty });
        }
    }

    // Framebuffers: every one the frame draws into or reads
    let events = index["events"].as_array().ok_or("index: events")?;
    let mut fbos: HashMap<String, (glow::Framebuffer, i32, i32)> = HashMap::new();
    for e in events {
        let kind = e[0].as_str().unwrap_or("");
        if matches!(kind, "fbo" | "clear" | "read") {
            let name = e[1].as_str().ok_or("fbo name")?;
            if fbos.contains_key(name) {
                continue;
            }
            let t = texs.get(if name == "out" { "out_tex" } else { name }).ok_or_else(|| format!("no texture for framebuffer {name}"))?;
            // SAFETY: a framebuffer made on the current context with a texture of it as its one colour attachment.
            unsafe {
                let fb = gl.create_framebuffer()?;
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t.tex), 0);
                gl.draw_buffers(&[glow::COLOR_ATTACHMENT0]);
                if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                    return Err(format!("framebuffer {name} is not complete"));
                }
                fbos.insert(name.to_owned(), (fb, t.w, t.h));
            }
        }
    }

    // SAFETY: waits for the uploads, so the frame's time is its own
    unsafe { gl.finish() };
    let textures_ms = t_textures.elapsed().as_secs_f64() * 1000.0;
    // What the calls carry, read and decoded once: only the GL calls are timed
    let mut payload: Vec<Option<Vec<u8>>> = Vec::with_capacity(events.len());
    for e in events {
        payload.push(match e[0].as_str().unwrap_or("") {
            "write" => Some(blob(e[2].as_str().ok_or("write: file")?)?),
            "uniform" => Some(hex(e[3].as_str().ok_or("uniform: bytes")?)?),
            _ => None,
        });
    }
    let mut rust = Vec::new();
    let mut times = Vec::new();
    for run in 0..runs.max(1) {
        let t_frame = std::time::Instant::now();
        let mut bound: Option<glow::Framebuffer> = None;
        let mut frame = Vec::new();
        for (e, data) in events.iter().zip(&payload) {
            let kind = e[0].as_str().unwrap_or("");
            let s = |k: usize| e[k].as_str().ok_or_else(|| format!("event {e}"));
            // SAFETY: each call works on objects made above on the current context.
            unsafe {
                match kind {
                    "write" => {
                        let t = texs.get(s(1)?).ok_or("write: no texture")?;
                        let data = data.as_deref().unwrap_or_default();
                        gl.active_texture(glow::TEXTURE0 + ctx.scratch_unit);
                        gl.bind_texture(t.target, Some(t.tex));
                        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
                        gl.tex_sub_image_2d(t.target, 0, 0, 0, t.w, t.h, t.format, t.ty, glow::PixelUnpackData::Slice(Some(data)));
                    }
                    "mipmaps" => {
                        let t = texs.get(s(1)?).ok_or("mipmaps: no texture")?;
                        gl.active_texture(glow::TEXTURE0 + ctx.scratch_unit);
                        gl.bind_texture(t.target, Some(t.tex));
                        gl.tex_parameter_i32(t.target, glow::TEXTURE_BASE_LEVEL, 0);
                        gl.tex_parameter_i32(t.target, glow::TEXTURE_MAX_LEVEL, 1000);
                        gl.generate_mipmap(t.target);
                        gl.tex_parameter_i32(t.target, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
                        gl.tex_parameter_i32(t.target, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                    }
                    "tex" => {
                        let t = texs.get(s(1)?).ok_or_else(|| format!("tex: no texture {}", e[1]))?;
                        gl.active_texture(glow::TEXTURE0 + num(&e[2]) as u32);
                        gl.bind_texture(t.target, Some(t.tex));
                    }
                    "fbo" => {
                        let (fb, fw, fh) = fbos[s(1)?];
                        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                        gl.viewport(0, 0, fw, fh);
                        bound = Some(fb);
                    }
                    "clear" => {
                        let (fb, _, _) = fbos[s(1)?];
                        let c: Vec<f32> = e[2].as_array().ok_or("clear colour")?.iter().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect();
                        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                        gl.clear_color(c[0], c[1], c[2], c[3]);
                        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
                        gl.bind_framebuffer(glow::FRAMEBUFFER, bound);
                    }
                    "uniform" => set_uniform(s(1)?, s(2)?, data.as_deref().unwrap_or_default())?,
                    "enable" | "disable" => {
                        for f in e.as_array().ok_or("flags")?.iter().skip(1) {
                            let cap = match f.as_str().unwrap_or("") {
                                "BLEND" => glow::BLEND,
                                "PROGRAM_POINT_SIZE" => glow::PROGRAM_POINT_SIZE,
                                "DEPTH_TEST" => glow::DEPTH_TEST,
                                "CULL_FACE" => glow::CULL_FACE,
                                "RASTERIZER_DISCARD" => glow::RASTERIZER_DISCARD,
                                other => return Err(format!("flag {other}")),
                            };
                            if kind == "enable" { gl.enable(cap) } else { gl.disable(cap) }
                        }
                    }
                    "blend" => gl.blend_func(num(&e[1]) as u32, num(&e[2]) as u32),
                    "draw" => {
                        let p = progs.get(s(1)?).ok_or("draw: no program")?;
                        let mode = match s(2)? {
                            "TRIANGLES" => glow::TRIANGLES,
                            "POINTS" => glow::POINTS,
                            m => return Err(format!("draw mode {m}")),
                        };
                        gl.use_program(Some(p.prog));
                        gl.bind_vertex_array(Some(p.vao));
                        gl.draw_arrays(mode, num(&e[3]) as i32, num(&e[4]) as i32);
                    }
                    "flush" => gl.flush(),
                    "read" => {
                        let (fb, fw, fh) = fbos[s(1)?];
                        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                        gl.read_buffer(glow::COLOR_ATTACHMENT0);
                        gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
                        frame = vec![0u8; fw as usize * fh as usize * 3];
                        gl.read_pixels(0, 0, fw, fh, glow::RGB, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut frame)));
                        gl.bind_framebuffer(glow::FRAMEBUFFER, bound);
                    }
                    other => return Err(format!("event {other} is not one the replay knows")),
                }
            }
        }

        times.push(t_frame.elapsed().as_secs_f64() * 1000.0);
        if run == 0 {
            rust = frame;
        }
    }
    let later = &mut times[usize::from(runs > 1)..];
    later.sort_by(f64::total_cmp);
    let frame_ms = later[later.len() / 2];
    // SAFETY: everything made above, deleted once on the current context.
    unsafe {
        for (fb, _, _) in fbos.into_values() {
            gl.delete_framebuffer(fb);
        }
        for t in texs.into_values() {
            gl.delete_texture(t.tex);
        }
        for p in progs.into_values() {
            gl.delete_vertex_array(p.vao);
            gl.delete_program(p.prog);
        }
    }
    let python = blob(index["frame_rgb"].as_str().ok_or("index: frame_rgb")?)?;
    Ok(Outcome {
        look: index["look"].as_str().unwrap_or("?").to_owned(),
        w,
        h,
        rust,
        python,
        source_mismatch,
        gl: format!("{} ({})", ctx.renderer, ctx.version),
        compile_ms,
        textures_ms,
        frame_ms,
    })
}

/// (PSNR in dB, infinite when identical; the largest difference of one channel; the share of channels that differ).
pub fn psnr(a: &[u8], b: &[u8]) -> (f64, u8, f64) {
    assert_eq!(a.len(), b.len(), "frames of different sizes");
    let (mut sq, mut worst, mut differ) = (0u64, 0u8, 0usize);
    for (x, y) in a.iter().zip(b) {
        let d = x.abs_diff(*y);
        sq += u64::from(d) * u64::from(d);
        worst = worst.max(d);
        differ += usize::from(d != 0);
    }
    let mse = sq as f64 / a.len().max(1) as f64;
    let db = if mse == 0.0 { f64::INFINITY } else { 10.0 * (255.0f64 * 255.0 / mse).log10() };
    (db, worst, differ as f64 / a.len().max(1) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_particles_reads_the_meta_comment() {
        assert_eq!(meta_particles("/* meta\n{\"title\": \"x\", \"particles\": 733184}\n*/\nvoid f(){}"), 733184);
        assert_eq!(meta_particles("/* other */ /* meta {\"title\": \"x\"} */"), 0);
        assert_eq!(meta_particles("void f(){}"), 0);
    }

    #[test]
    fn psnr_of_frames() {
        assert_eq!(psnr(&[1, 2, 3], &[1, 2, 3]).0, f64::INFINITY);
        let (db, worst, share) = psnr(&[0, 0, 0, 0], &[0, 0, 0, 2]);
        assert!((db - 10.0 * (255.0f64 * 255.0 / 1.0).log10()).abs() < 1e-9);
        assert_eq!((worst, share), (2, 0.25));
    }
}
