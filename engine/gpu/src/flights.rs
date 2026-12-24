//! Volcano's stones and sprays, measured (shaders/scenes/volcano.glsl, core::volcano): does a stone go out in the air, does it change its size or its pace
//! within a frame, does it hang where it should fall, does the ground swallow it; does a spark go out on its way (`waveform-engine dev volcano-check`;
//! tests/volcano.rs does it on the tests' own song).
//!
//! The owner, of the seventh draft (2026-12-23): "the rocks and rock physics are glitchy and horrible during explosions/drops, with disappearing rocks,
//! reappearing rocks, etc.", "fountain sprays also get cut off for some reason (but not all the time)", "particles and rocks seem to have too much air
//! resistance or drag once velocity wears off".
//!
//! Where a thing is on a frame is read back from the look's own vertex stages, fed by the engine: there is no second copy of the motion to keep in step.
//! What the look calls its rows and counts is read out of its text. Pixels are those of a 1440p picture; lengths are the look's units, some 600 m.

use std::path::Path;

use waveform_core::analysis::project::Features;
use waveform_core::colors::hex_to_linear;
use waveform_core::scenes::{self, read_text};
use waveform_core::solid::{self, VERTEX};
use waveform_core::volcano::LAVA;
use waveform_core::{motion, np};

use crate::engine::{Engine, Scene, Shot};
use crate::gl::{Mesh, Program};

/// The picture that everything is measured in, and the smaller one in which the stones are drawn to see how much they cover.
const PICTURE: (usize, usize) = (2560, 1440);
const DRAWN: (usize, usize) = (1280, 720);
/// The seconds of shutter a sub-sample stands for at the quality "high".
const STEP: f64 = 0.5 / 60.0 / 4.0;
/// Corners asked about of every stone.
const CORNERS: usize = 14;
/// A second difference is taken over twice this many frames (a tenth of a second each).
const SPAN: usize = 6;
const RING: usize = 2 * SPAN + 1;
/// A spark is seen when the brightest place of its streak is this bright (linear light, 1 is white).
const SEEN: f32 = 0.03;
/// What has left the rock so long after its drop was thrown by nothing any more, and may go no higher than this over the place it left: seconds, units.
pub const LATE: f64 = 0.7;
pub const CLIMBS: f32 = 0.3;
/// Pixels a frame by which a stone in the air may change its way within a frame: a tenth of a second from rest to a unit a second is 0.3.
pub const JOLT: f32 = 0.5;

/// Pixels a frame by which a lump of lava may change its way in the air within a frame, and the share of its size: it is a liquid, and draws its ends in as it tears off.
pub const TUG: f32 = 3.0;
pub const SWELL: f32 = 0.25;

/// What the solid things' own stage says of a corner, put behind it.
const ASK_SOLIDS: &str = "
out vec4 o_a;                          // where it is in the picture, pixels from its middle; how far before us; 1: it is drawn
out vec4 o_b;                          // where it is about the mountain's middle; how high over the ground that is drawn there, or over the sea
out float o_c;                         // 1: lava lies there, 2: the sea
void main(){
    wf_solids();
    o_a = o_b = vec4(0.0);
    o_c = 0.0;
    if(dot(at_, at_) < 1e-9) return;
    vec3 q = at_ - vec3(AT.x, 0.0, AT.z);
    ASK = q.y;
    float h = height(q.xz, 1.0);
    o_a = vec4(gl_Position.xy / gl_Position.w * 0.5 * u_res, gl_Position.w, 1.0);
    o_b = vec4(q, q.y - max(h, 0.0));
    o_c = h < 0.0 ? 2.0 : MELT > 0.01 ? 1.0 : 0.0;
}";
const SOLID_SAYS: usize = 9;

/// What the points' own stage says of a point, put behind it.
const ASK_POINTS: &str = "
out vec4 o_a;                          // where it is in the picture, pixels from its middle; its light in all; how bright its brightest place is
out vec4 o_b;                          // where it is about the mountain's middle; how high over the ground that is drawn there, or over the sea
out vec3 o_c;                          // 0: it is in the air, 1: at the ground, 2: at the crater's mouth or on lava, 3: at the sea; how far it is from where it left; 1: it
                                       // is there at the frame's very moment, 2 more: only one end of its streak is there
void main(){
    wf_points();
    vec4 path = wfPath, glow = wfGlow;
    vec3 deep = wfDeep, light, d;
    vec2 c;
    float r;
    o_a = o_b = vec4(0.0);
    o_c = vec3(0.0);
    if(glow.w <= 0.0) return;
    bool on = wfAsk(gl_VertexID, 0.0, c, r, light, d);                // (exactly at the frame's moment)
    vec3 from = ORIGIN;
    float l = luma(glow.rgb), len = length(path.zw - path.xy);
    if(!on){ c = 0.5 * (path.xy + path.zw) / (0.5 * u_res.y); d = deep; }
    setup();
    BEFORE = false;
    vec3 q = EYEAT + normalize(vec3(c.x * FLIP, c.y - HZ, FOC)) * (d.x + 0.03) - vec3(AT.x, 0.0, AT.z);
    ASK = q.y;
    float gap = q.y - max(height(q.xz, 1.0), 0.0), low = min(gap, q.y - max(height(q.xz, 0.0), 0.0));       // (it may lie on a plainer ground than is drawn)
    bool lava = MELT > 0.005 && low < 0.12;
    o_a = vec4(c * 0.5 * u_res.y, l * glow.w * glow.w, l * min(1.0, 1.7725 * glow.w / max(len, 1e-3)));
    o_b = vec4(q, gap);
    o_c = vec3(q.y < 0.04 ? 3.0 : length((q.xz - ORG.xz) * OVAL) < 0.42 && q.y < ORG.y + 0.30 || lava ? 2.0 : low < 0.06 ? 1.0 : 0.0, distance(q, from), (on ? 1.0 : 0.0) + (len < 1e-4 ? 2.0 : 0.0));
}";
const POINT_SAYS: usize = 11;

// ------------------------------------------------------------------------------------------------ the look's own names
/// The numbers a look's text gives names to (`const int NAME = 12 * 6500, OTHER = NAME + 3;`), in its order, each with the number of its statement and the
/// first number its text says.
pub struct Names(Vec<(usize, String, f64, f64)>);

impl Names {
    pub fn of(src: &str) -> Names {
        let text: String = src.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
        let mut all = Names(Vec::new());
        for (k, rest) in ["const int ", "const float "].iter().flat_map(|w| text.match_indices(w).map(|(at, w)| &text[at + w.len()..])).enumerate() {
            for part in rest.split(';').next().unwrap_or("").split(',') {
                let Some((name, sum)) = part.split_once('=') else { continue };
                let words: Vec<String> = words(sum);
                let first = words.iter().find_map(|w| w.parse::<f64>().ok()).unwrap_or(0.0);
                if let Some(v) = all.sum(&words) {
                    all.0.push((k, name.trim().to_owned(), v, first));
                }
            }
        }
        all
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        self.0.iter().find(|n| n.1 == name).map(|n| n.2)
    }

    fn need(&self, name: &str) -> Result<usize, String> {
        self.get(name).map(|v| v as usize).ok_or_else(|| format!("the look has no `const int {name} = ...`"))
    }

    /// a + b * c - d: products first, no brackets.
    fn sum(&self, words: &[String]) -> Option<f64> {
        let (mut sum, mut product, mut op) = (0.0, None::<f64>, "+");
        let mut sign = 1.0;
        for w in words {
            match w.as_str() {
                "+" | "-" if product.is_some() => {
                    sum += sign * product.take()?;
                    (sign, op) = (if w == "+" { 1.0 } else { -1.0 }, "+");
                }
                "*" => op = "*",
                "/" => op = "/",
                _ => {
                    let v = w.parse::<f64>().ok().or_else(|| self.get(w))?;
                    product = Some(match (product, op) {
                        (Some(p), "*") => p * v,
                        (Some(p), "/") => p / v,
                        (None, _) => v,
                        _ => return None,
                    });
                }
            }
        }
        Some(sum + sign * product?)
    }
}

fn words(s: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    for c in s.trim().chars() {
        if "+-*/()[]".contains(c) {
            out.extend([c.to_string(), String::new()]);
        } else if c.is_whitespace() {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push(c);
        }
    }
    out.retain(|w| !w.is_empty());
    out
}

/// A kind of point: the look's own name for it, its numbers, and in how many places in turn a kick stands that has one of them (0: its numbers are its own).
#[derive(Clone, Debug, PartialEq)]
pub struct Class {
    pub name: String,
    pub from: usize,
    pub count: usize,
    pub places: usize,
}

/// The kinds of points: the names in the statement that begins with FOUNTAIN, in the order of their numbers; the lightning's eight bolts stand before HOUSES.
pub fn classes(names: &Names, particles: usize) -> Result<Vec<Class>, String> {
    let k = names.0.iter().find(|n| n.1 == "FOUNTAIN").ok_or("the look has no `const int FOUNTAIN = ...`")?.0;
    let mut out: Vec<Class> = Vec::new();
    let mut from = 0;
    let mut push = |name: &str, count: usize, places: usize| {
        out.push(Class { name: name.to_lowercase(), from, count, places });
        from += count;
    };
    for (_, name, v, first) in names.0.iter().filter(|n| n.0 == k) {
        if name == "HOUSES" {
            push("BOLTS", 8 * names.need("BOLT")?, 0);
        }
        push(name, *v as usize, if name == "BEATS" || name == "LANDED" { *first as usize } else { 0 });
    }
    if from != particles {
        return Err(format!(
            "the look's kinds of points are {from} in all and its meta says {particles}: `const int FOUNTAIN = ...` must name them all, in order"
        ));
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------------- a frame
/// A stone on a frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stone {
    pub on: bool,
    /// what it does, the simulation's own number: 1 with its plate, 2 with its block, 3 by itself, a half more: it lies; 4 it sinks; 5 it is gone; 0 it has
    /// not gone yet
    pub state: f32,
    /// its middle, pixels from the picture's, and units from the mountain's; how far before us
    pub p: [f32; 2],
    pub at: [f32; 3],
    pub far: f32,
    /// where the simulation has it, how fast it goes, and when its rock went, seconds of the song
    pub held: [f32; 3],
    pub pace: [f32; 3],
    pub went: f32,
    /// how large it is: its corners' mean distance from its middle, units; the area of its outline, pixels
    pub size: f32,
    pub area: f32,
    /// how high its lowest corner is over the ground, how much of it is under it, and what is there: 0 ground, 1 lava, 2 the sea
    pub gap: f32,
    pub under: f32,
    pub place: u8,
}

impl Stone {
    pub fn seen(&self) -> bool {
        self.on && self.far > 1.0 && self.p[0].abs() < 1300.0 && self.p[1].abs() < 740.0
    }

    /// Nothing holds it.
    pub fn flies(&self) -> bool {
        self.on && self.gap > 0.004
    }
}

/// A lump of the lava that an explosion throws (the look's rows from CLOT_AT on), on a frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lump {
    /// it is drawn
    pub on: bool,
    /// its rope's own number (0: there is none), and when that left, seconds of the song
    pub rope: f32,
    pub left: f32,
    /// when it came down (0: it flies), and on what: 0 rock, 1 lava, 2 the sea, 3 a wall, into which it flew
    pub down: f32,
    pub place: u8,
    /// its middle, pixels from the picture's, and units from the mountain's; how far before us; its corners' mean distance from its middle, units
    pub p: [f32; 2],
    pub at: [f32; 3],
    pub far: f32,
    pub size: f32,
    /// how high its lowest corner is over the ground, and its highest
    pub gap: f32,
    pub top: f32,
}

impl Lump {
    pub fn flies(&self) -> bool {
        self.on && self.down == 0.0
    }

    /// It is in the picture, and larger than a spark.
    pub fn seen(&self) -> bool {
        self.on && self.far > 1.0 && self.p[0].abs() < 1280.0 && self.p[1].abs() < 720.0 && self.wide() > 1.5
    }

    /// Its radius in the picture, pixels.
    pub fn wide(&self) -> f32 {
        self.size * 1.75 * 720.0 / self.far.max(1.0)
    }
}

/// Where a look keeps its clots, and the corners of theirs that its stage is asked about.
struct Clots {
    mesh: Mesh,
    row: usize,
    /// how many ropes there are of each kind, and lumps of one
    kinds: [(usize, usize); 2],
}

/// Corners of a lump: four round its middle, two toward each end. How far along and how far round it.
const POINTS: [[f32; 2]; 8] = [[0.5, 0.0], [0.5, 0.25], [0.5, 0.5], [0.5, 0.75], [0.17, 0.1], [0.17, 0.6], [0.83, 0.35], [0.83, 0.85]];

/// The area of the outline round some points.
fn outline(p: &mut [[f32; 2]]) -> f32 {
    p.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let mut area = 0.0;
    for turn in [1.0f32, -1.0] {
        let mut hull: [[f32; 2]; CORNERS + 1] = [[0.0; 2]; CORNERS + 1];
        let mut n = 0;
        for q in p.iter() {
            while n > 1
                && turn * ((hull[n - 1][0] - hull[n - 2][0]) * (q[1] - hull[n - 2][1]) - (hull[n - 1][1] - hull[n - 2][1]) * (q[0] - hull[n - 2][0])) <= 0.0
            {
                n -= 1;
            }
            hull[n] = *q;
            n += 1;
        }
        area += turn * (1..n).map(|i| 0.5 * (hull[i - 1][0] * hull[i][1] - hull[i][0] * hull[i - 1][1])).sum::<f32>();
    }
    area.abs()
}

/// What is asked about: a look's stones and points on the frames of one song.
pub struct Flights<'a> {
    pub f: &'a Features,
    eng: Engine,
    scene: Scene,
    pal: Vec<[f32; 3]>,
    pub seed: f64,
    pub names: Names,
    pub classes: Vec<Class>,
    corners: (Program, Mesh),
    points: Option<Program>,
    /// the simulation's rows of the stones, and how many rows they take
    rocks: (usize, usize),
    pub pieces: usize,
    /// which break takes each stone, and how strong its rock is
    pub breaks: Vec<(usize, f32)>,
    /// the great stones that fly as far as the sea, if the look has any, and the row of the simulation that holds the splashes
    pub hearts: Vec<usize>,
    splashes: Option<usize>,
    clots: Option<Clots>,
    /// the seconds it took: the look's own work and its stones, its points, the counting
    pub took: [f64; 3],
}

impl<'a> Flights<'a> {
    /// sprays: the points too (they take most of the time).
    pub fn new(root: &Path, f: &'a Features, look: &str, seed: f64, sprays: bool) -> Result<Flights<'a>, String> {
        let mut eng = Engine::new(root, DRAWN.0, DRAWN.1, 1)?;
        eng.shutter = 0.0;
        let scene = eng.load_bare(look)?;
        let names = Names::of(&read_text(&scenes::scenes_dir(root).join(format!("{look}.glsl")))?);
        let classes = classes(&names, scene.meta.num("particles", 0.0) as usize)?;
        let pieces = names.need("PIECES")?;
        let g = (solid::maker(scene.meta.str("solid")).ok_or("no solid things")?.geometry)(seed);
        let told = |row: usize, k: usize| -> [f32; 4] {
            let at = 4 * (g.width * (row + k / g.width) + k % g.width);
            std::array::from_fn(|i| g.table[at + i])
        };
        // of every stone the corners that lie farthest from each other
        let mut all: Vec<Vec<[f32; 3]>> = vec![Vec::new(); pieces];
        for v in g.vertices.chunks_exact(4 * VERTEX).filter(|v| v[4] < 2.5) {
            let own = &mut all[(v[3] + 0.5) as usize];
            let c = [v[0], v[1], v[2]];
            if !own.contains(&c) {
                own.push(c);
            }
        }
        let (at_piece, at_size, at_block, cells) = (names.need("AT_PIECE")?, names.need("AT_SIZE")?, names.need("AT_BLOCK")?, names.need("CELLS")?);
        let mut asked = Vec::with_capacity(pieces * CORNERS * 4 * VERTEX);
        let mut breaks = Vec::with_capacity(pieces);
        for (n, own) in all.iter().enumerate() {
            let deep = told(at_size, n)[1].max(0.05);
            let apart = |a: &[f32; 3], b: &[f32; 3]| (a[0] - b[0]).powi(2) + ((a[1] - b[1]) / 1.42).powi(2) + ((a[2] - b[2]) * deep).powi(2);
            let mut some: Vec<[f32; 3]> = own.first().copied().into_iter().collect();
            while some.len() < CORNERS.min(own.len()) {
                let next = own.iter().map(|c| (some.iter().map(|s| apart(c, s)).fold(f32::MAX, f32::min), c)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
                some.push(*next.1);
            }
            for k in 0..CORNERS {
                let c = if some.is_empty() { [0.0; 3] } else { some[k % some.len()] };
                asked.extend([c[0], c[1], c[2], n as f32]);
                asked.extend([0.0; (VERTEX - 1) * 4]);
            }
            let block = told(at_piece, n)[3];
            breaks.push(if block < -0.5 {
                (9, 9.0)
            } else {
                let whose = (told(at_block + 1, (block + 0.5) as usize)[3] + 0.5) as usize;
                (whose / cells, told(1, whose % cells)[whose / cells])
            });
        }
        let corner = eng.asker(&scene, true, ASK_SOLIDS, &["o_a", "o_b", "o_c"])?;
        let mesh = Mesh::new(&eng.ctx, &asked, VERTEX, &[&corner])?;
        let points = sprays.then(|| eng.asker(&scene, false, ASK_POINTS, &["o_a", "o_b", "o_c"])).transpose()?;
        let named = scenes::palette_hex(root)?;
        let pal = named.iter().find(|p| p.0 == "ember").ok_or("no palette \"ember\"")?.1.iter().map(|h| hex_to_linear(h)).collect();
        let rocks = (names.need("ROCKS")?, pieces.div_ceil(512));
        // (the table's first row names them, from its place 256 on)
        let hearts =
            (0..names.get("FAR_ONES").unwrap_or(0.0) as usize).map(|k| told(0, 256 + k)[0]).filter(|n| *n > -0.5).map(|n| (n + 0.5) as usize).collect();
        let splashes = names.get("SPLASH").map(|v| v as usize);
        let clots = match ["CLOT_AT", "GREAT", "BEADS", "SMALL", "PAIR"].map(|n| names.get(n).map(|v| v as usize)) {
            [Some(row), Some(great), Some(beads), Some(small), Some(pair)] => {
                let mut asked = Vec::new();
                for (n, k) in (0..great + small).flat_map(|n| (0..if n < great { beads } else { pair }).map(move |k| (n, k))) {
                    for [along, round] in POINTS {
                        asked.extend([along, round, k as f32, n as f32, f32::from(LAVA), 0.0, 0.0, 0.0]);
                        asked.extend([0.0; (VERTEX - 2) * 4]);
                    }
                }
                Some(Clots { mesh: Mesh::new(&eng.ctx, &asked, VERTEX, &[&corner])?, row, kinds: [(great, beads), (small, pair)] })
            }
            _ => None,
        };
        Ok(Flights {
            f,
            eng,
            scene,
            pal,
            seed,
            names,
            classes,
            corners: (corner, mesh),
            points,
            rocks,
            pieces,
            breaks,
            hearts,
            splashes,
            clots,
            took: [0.0; 3],
        })
    }

    /// Frame i: where every stone is.
    pub fn stones(&mut self, i: usize) -> Vec<Stone> {
        let shot = Shot { mix: 0.0, pal: &self.pal, seed: self.seed, fade: 1.0, overlay: 0.0 };
        self.eng.draw_frame(self.f, i, &mut self.scene, None, None, &shot);
        let [held, pace] = [0, 1].map(|field| self.scene.state(field, self.rocks.0, self.rocks.1));
        self.eng.tell_asker(&self.corners.0, &self.scene, self.f, i, &shot, PICTURE, STEP);
        let said = self.corners.1.ask(0, SOLID_SAYS).expect("what the look's solid stage says");
        let one = |(n, c): (usize, &[f32])| -> Stone {
            let (h, v) = (held[n], pace[n]);
            let mut s = Stone { state: h[3], held: [h[0], h[1], h[2]], pace: [v[0], v[1], v[2]], went: v[3], gap: f32::MAX, ..Stone::default() };
            let (mut p, mut k, mut under) = ([[0f32; 2]; CORNERS], 0, 0);
            for v in c.chunks_exact(SOLID_SAYS).filter(|v| v[3] > 0.5) {
                p[k] = [v[0], v[1]];
                k += 1;
                (0..3).for_each(|a| s.at[a] += v[4 + a]);
                s.far += v[2];
                s.gap = s.gap.min(v[7]);
                under += usize::from(v[7] < 0.0);
                s.place = s.place.max(v[8] as u8);
            }
            if k > 0 {
                let over = 1.0 / k as f32;
                s.on = true;
                s.at = s.at.map(|x| x * over);
                (s.far, s.under) = (s.far * over, under as f32 * over);
                s.p = p[..k].iter().fold([0.0; 2], |m, q| [m[0] + q[0] * over, m[1] + q[1] * over]);
                let far = |v: &[f32]| ((v[4] - s.at[0]).powi(2) + (v[5] - s.at[1]).powi(2) + (v[6] - s.at[2]).powi(2)).sqrt();
                s.size = c.chunks_exact(SOLID_SAYS).filter(|v| v[3] > 0.5).map(far).sum::<f32>() * over;
                s.area = if s.far > 1.0 { outline(&mut p[..k]) } else { 0.0 };
            }
            s
        };
        // (a few hundred stones a thread)
        let each = self.pieces.div_ceil(8);
        std::thread::scope(|scope| {
            let mut all = Vec::new();
            for (k, part) in said.chunks(each * SOLID_SAYS * CORNERS).enumerate() {
                let one = &one;
                all.push(scope.spawn(move || part.chunks_exact(SOLID_SAYS * CORNERS).enumerate().map(|(n, c)| one((k * each + n, c))).collect::<Vec<Stone>>()));
            }
            all.into_iter().flat_map(|t| t.join().expect("the stones")).collect()
        })
    }

    /// The lumps of lava on the frame looked at last (stones()); none if the look has no such thing.
    pub fn lumps(&self) -> Vec<Lump> {
        let Some(c) = &self.clots else { return Vec::new() };
        let said = c.mesh.ask(0, SOLID_SAYS).expect("what the look's solid stage says");
        let [a, b] = [0, 1].map(|field| self.scene.state(field, c.row, 4));
        let mut out = Vec::new();
        for (kind, &(ropes, each)) in c.kinds.iter().enumerate() {
            for (n, k) in (0..ropes).flat_map(|n| (0..each).map(move |k| (n, k))) {
                let (rope, cell) = (a[if kind == 0 { n } else { c.kinds[0].0 + n }], 512 * (2 + kind) + n * each + k);
                let mut l = Lump { gap: f32::MAX, top: f32::MIN, ..Lump::default() };
                if rope[0] > 0.0 && (k as f32) < rope[3] - 0.5 {
                    (l.left, l.rope) = (rope[0], rope[1]);
                    if a[cell][3] >= rope[0] {
                        (l.down, l.place) = (a[cell][3], b[cell][2] as u8);
                    }
                }
                let says: Vec<&[f32]> = said[out.len() * POINTS.len() * SOLID_SAYS..][..POINTS.len() * SOLID_SAYS].chunks_exact(SOLID_SAYS).collect();
                if says.iter().all(|v| v[3] > 0.5) {
                    l.on = true;
                    for v in &says[..4] {
                        (0..2).for_each(|x| l.p[x] += 0.25 * v[x]);
                        (0..3).for_each(|x| l.at[x] += 0.25 * v[4 + x]);
                        l.far += 0.25 * v[2];
                    }
                    for v in &says {
                        l.size += ((v[4] - l.at[0]).powi(2) + (v[5] - l.at[1]).powi(2) + (v[6] - l.at[2]).powi(2)).sqrt() / says.len() as f32;
                        (l.gap, l.top) = (l.gap.min(v[7]), l.top.max(v[7]));
                    }
                }
                out.push(l);
            }
        }
        out
    }

    /// How much of the picture the stones cover on the frame looked at last, in tiles of 64 x 64 pixels.
    pub fn covered(&self) -> Vec<f32> {
        let (w, h) = DRAWN;
        let side = 32;
        let mut tiles = vec![0u32; w.div_ceil(side) * h.div_ceil(side)];
        for (y, row) in self.scene.covered().chunks_exact(w).enumerate() {
            for (x, part) in row.chunks(side).enumerate() {
                tiles[y / side * w.div_ceil(side) + x] += part.iter().map(|v| u32::from(*v)).sum::<u32>();
            }
        }
        let each = (PICTURE.0 * PICTURE.1) as f32 / (w * h) as f32 / 255.0;
        tiles.into_iter().map(|t| t as f32 * each).collect()
    }

    /// What the points say of themselves on frame i, which must be the frame looked at last: POINT_SAYS numbers each.
    fn sprays(&mut self, i: usize) -> Vec<f32> {
        let shot = Shot { mix: 0.0, pal: &self.pal, seed: self.seed, fade: 1.0, overlay: 0.0 };
        let Some(p) = &self.points else { return Vec::new() };
        self.eng.tell_asker(p, &self.scene, self.f, i, &shot, PICTURE, STEP);
        let all = self.classes.iter().map(|c| c.count).sum::<usize>();
        p.ask(0, all as i32, POINT_SAYS).expect("what the look's points say")
    }

    /// What point `id` says of itself on frame i (ASK_POINTS): x, y, light, brightest; where it is; its height over the ground; what is there; how far it has
    /// come; 1: it is there at the frame's own moment.
    pub fn point(&mut self, i: usize, id: usize) -> Vec<f32> {
        self.stones(i);
        let shot = Shot { mix: 0.0, pal: &self.pal, seed: self.seed, fade: 1.0, overlay: 0.0 };
        let Some(p) = &self.points else { return Vec::new() };
        self.eng.tell_asker(p, &self.scene, self.f, i, &shot, PICTURE, STEP);
        p.ask(id as i32, 1, POINT_SAYS).expect("what the look's points say")
    }

    /// The numbers of the last kicks on frame i, the newest first.
    fn kicks(&mut self, i: usize) -> Vec<f32> {
        self.eng.scalars(self.f, i).beats.iter().map(|b| b[2]).collect()
    }

    /// How much of the summit is broken on the frame looked at last (the simulation's own number; 0 .. 3).
    fn broken(&self) -> f32 {
        self.scene.state(0, 0, 1)[11][2]
    }
}

// --------------------------------------------------------------------------------------------- what they do over time
/// Something that went wrong at a moment.
#[derive(Clone, Debug)]
pub struct Fault {
    pub frame: usize,
    pub who: usize,
    /// pixels (its area, or how far it jumped)
    pub much: f32,
    pub state: (f32, f32),
    pub gap: f32,
    pub p: [f32; 2],
}

/// A stone that left the rock long after its drop and yet went up.
#[derive(Clone, Debug)]
pub struct Climb {
    pub who: usize,
    /// when its rock went, seconds of the song and after its drop, and on which frame it flew by itself
    pub went: f64,
    pub after: f64,
    pub alone: usize,
    /// how far over the place it left it was at the most, units; on which frame, and where in the picture
    pub up: f32,
    pub top: usize,
    pub p: [f32; 2],
    /// how large it is: its corners' mean distance from its middle, units; its outline at the most, pixels. great: one of those that fly as far as the sea
    pub size: f32,
    pub area: f32,
    pub great: bool,
}

/// A stone that fell into the sea.
#[derive(Clone, Debug)]
pub struct Fall {
    pub frame: usize,
    pub who: usize,
    pub great: bool,
    /// where it struck, from the mountain's middle, and how far that is before us; in the picture
    pub at: [f32; 3],
    pub far: f32,
    pub p: [f32; 2],
    pub size: f32,
    /// how fast it went then, units a second
    pub pace: [f32; 3],
    /// the simulation has made a splash of it
    pub splash: bool,
}

/// Numbers of which the middle and the ends are wanted.
#[derive(Clone, Debug, Default)]
pub struct Many(Vec<f32>);

impl Many {
    fn put(&mut self, v: f32) {
        if v.is_finite() && self.0.len() < 4_000_000 {
            self.0.push(v);
        }
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn at(&self, percent: f64) -> f32 {
        if self.0.is_empty() { f32::NAN } else { np::percentile_mut(&mut self.0.clone(), percent) }
    }

    pub fn share_under(&self, v: f32) -> f64 {
        self.0.iter().filter(|x| **x < v).count() as f64 / self.0.len().max(1) as f64
    }

    /// The middle, and where nine tenths of them lie.
    pub fn said(&self) -> [f32; 3] {
        [50.0, 5.0, 95.0].map(|p| self.at(p))
    }
}

/// What the lumps of lava did between two frames of a song.
#[derive(Default)]
pub struct Lava {
    pub flew: usize,
    /// how many were in the air at once
    pub most: usize,
    /// they went out in the air, or on the ground while one still saw them
    pub vanished: Vec<Fault>,
    /// they changed their way, or their size, at once in the air (TUG, SWELL)
    pub jolted: Vec<Fault>,
    pub popped: Vec<Fault>,
    /// what they came down on (Lump::place), and the lowest place on rock, units over the sea
    pub down: [usize; 4],
    pub lowest: Option<f32>,
}

impl Lava {
    /// One lump, one frame on. moved: its last movement, pixels.
    fn step(&mut self, was: &Lump, now: &Lump, moved: &mut Option<[f32; 2]>, who: usize, i: usize, fps: f32) {
        let fault = |much: f32, l: &Lump| Fault { frame: i, who, much, state: (was.down, now.down), gap: l.gap, p: l.p };
        let (same, age) = (was.rope == now.rope && was.left == now.left, i as f32 / fps - now.left);
        self.flew += usize::from(now.flies() && !(same && was.flies()));
        if was.seen() {
            let gone = !same || !now.on;
            if gone && was.top > 0.02 && (was.flies() || was.place == 0 || was.place == 3) {
                self.vanished.push(fault(was.wide(), was));
            }
        }
        if now.rope != 0.0 && now.down > 0.0 && !(same && was.down > 0.0) {
            self.down[usize::from(now.place).min(3)] += 1;
            if now.place == 0 {
                self.lowest = Some(self.lowest.map_or(now.at[1], |l| l.min(now.at[1])));
            }
        }
        if !(same && was.flies() && now.flies()) {
            *moved = None;
            return;
        }
        let m = [now.p[0] - was.p[0], now.p[1] - was.p[1]];
        if now.seen() && age > 0.25 {
            if let Some(old) = *moved {
                let tug = (m[0] - old[0]).hypot(m[1] - old[1]);
                if tug > TUG {
                    self.jolted.push(fault(tug, now));
                }
            }
            if (now.size - was.size).abs() > SWELL * now.size.max(was.size) {
                self.popped.push(fault(now.wide() - was.wide(), now));
            }
        }
        *moved = Some(m);
    }
}

/// What the stones did between two frames of a song.
#[derive(Default)]
pub struct Stones {
    pub frames: usize,
    /// and the lava thrown with them
    pub lava: Lava,
    pub flew: usize,
    /// they went out in the air: one frame there, the next one not (or a tenth of what they were)
    pub vanished: Vec<Fault>,
    /// they came out of nothing in the air
    pub appeared: Vec<Fault>,
    /// their size changed by a twelfth or more within a frame, in the air
    pub popped: Vec<Fault>,
    /// they changed their way within a frame with nothing there that they could have struck (much: pixels a frame)
    pub jolted: Vec<Fault>,
    /// the area that is covered, or no longer covered, within a frame though nothing moved over it: (frame, pixels)
    pub jumps: Vec<(usize, f32)>,
    /// rock that is gone from the mountain and was never seen to fly
    pub never: usize,
    /// they went up by themselves long after their drop, the largest first (of those that were seen to leave)
    pub late: Vec<Climb>,
    /// they fell into the sea
    pub sunk: Vec<Fall>,
    /// how much of its rock each has lost between the moment it flew by itself and the ground, 0..1, and of all of them together
    pub shrunk: Many,
    volume: (f64, f64),
    /// how fast they fall, units a second a second: in the half second after they part, and later
    pub pushed: Many,
    pub falls: Many,
    /// what share of its greatest speed over the ground each has lost 0.3 s later (their weight takes nothing of that)
    pub lost: Many,
    /// how fast they go in the picture while they fly, pixels a second
    pub speed: Many,
    /// of the time on the ground: under it by more than half; and how often a second one goes under or comes out again
    pub hidden: (usize, usize),
    pub blinks: usize,
}

impl Stones {
    pub fn rock_lost(&self) -> f64 {
        1.0 - self.volume.1 / self.volume.0.max(1e-12)
    }

    pub fn hides(&self) -> f64 {
        self.hidden.0 as f64 / self.hidden.1.max(1) as f64
    }

    /// Of a stone on the ground, a second.
    pub fn blinks_a_second(&self, fps: usize) -> f64 {
        self.blinks as f64 / (self.hidden.1.max(1) as f64 / fps as f64)
    }
}

#[derive(Clone, Default)]
struct Track {
    now: Stone,
    /// its last movement that counts, pixels a frame, and on which frame
    moved: Option<([f32; 2], usize)>,
    /// how many frames it has flown without a break, and where it was on the last ones
    air: usize,
    ring: [[f32; 3]; RING],
    /// the frame it was seen first, and when it flew by itself first, with its size then
    born: Option<usize>,
    alone: Option<(usize, f32)>,
    landed: bool,
    weighed: bool,
    /// its greatest speed over the ground in its first seconds and when, in units a second
    peak: (f32, usize),
    judged: bool,
    hides: Option<bool>,
    /// the lowest it was before it flew by itself, if it was seen to go; the highest it was, when and where; its outline at the most
    low: Option<f32>,
    top: (f32, usize, [f32; 2]),
    most: f32,
}

/// A frame on which light went out or came on at once: which, how many points, their light, its share of what their kind had there.
pub type Moment = (usize, usize, f32, f32);

/// The points of one kind.
#[derive(Clone, Debug)]
pub struct Sprays {
    pub class: Class,
    /// how many are seen on a frame, on the average
    pub seen: f64,
    /// their light, and what of it went out (came on) in the air within a frame, over all frames
    pub light: f64,
    pub cut: f64,
    pub came: f64,
    pub cuts: usize,
    /// the same of those that lie on the ground, whose light nobody expects to go out within a frame either; (frame, how many, their light, its share)
    pub lay: f64,
    pub doused: f64,
    pub dark: Vec<Moment>,
    /// of those seen in the air: how many of them, over all frames, and how many had only one end of their streak (the look says the other is not there)
    pub flying: usize,
    pub half: usize,
    /// (frame, how many, their light, its share of what their kind had in the air) where any went out, and where any came on
    pub worst: Vec<Moment>,
    pub sudden: Vec<Moment>,
    /// how fast they fall half a second after they left and later, units a second a second
    pub falls: Many,
    /// what share of its speed over the ground each has lost 0.3 s after it left
    pub lost: Many,
    /// how far from where it left each is seen first, pixels
    pub first: Many,
    /// how fast those that are seen go in the picture, from half a second after they left, pixels a second
    pub speed: Many,
    /// a few that went out: (the frame, its number on the frame before)
    pub some: Vec<(usize, usize)>,
}

/// A few of the points, followed: from their first frame on, if that was looked at (else age stays 0).
#[derive(Clone, Copy, Default)]
struct Follow {
    age: usize,
    air: usize,
    fast: f32,
    seen: bool,
    ring: [[f32; 3]; RING],
}

/// One in so many points is followed.
const FEW: usize = 5;

/// Frames first ..= last of a song, looked at one after the other.
pub fn watch(w: &mut Flights, first: usize, last: usize, mut each: impl FnMut(usize)) -> (Stones, Vec<Sprays>) {
    let (f, fps) = (w.f, w.f.fps as f32);
    let mut out = Stones::default();
    let mut track = vec![Track::default(); w.pieces];
    let mut lava: Vec<(Lump, Option<[f32; 2]>)> = Vec::new();
    let drops: Vec<usize> = (first.max(1)..=last).filter(|&i| motion::drops_at(f, i)[0] > motion::drops_at(f, i - 1)[0]).collect();
    let mut kinds: Vec<Sprays> = w
        .classes
        .iter()
        .map(|c| Sprays {
            class: c.clone(),
            seen: 0.0,
            light: 0.0,
            cut: 0.0,
            came: 0.0,
            cuts: 0,
            lay: 0.0,
            doused: 0.0,
            dark: Vec::new(),
            flying: 0,
            half: 0,
            worst: Vec::new(),
            sudden: Vec::new(),
            falls: Many::default(),
            lost: Many::default(),
            first: Many::default(),
            speed: Many::default(),
            some: Vec::new(),
        })
        .collect();
    let mut follow: Vec<Vec<Follow>> = w.classes.iter().map(|c| vec![Follow { seen: true, ..Follow::default() }; c.count.div_ceil(FEW) + c.places]).collect();
    let (mut tiles, mut before, mut kicks, mut turned): (Vec<f32>, Vec<f32>, Vec<f32>, usize) = (Vec::new(), Vec::new(), Vec::new(), 0);
    let grid = DRAWN.0.div_ceil(32);
    for i in first..=last {
        each(i);
        let mut clock = std::time::Instant::now();
        let mut lap = |w: &mut Flights, k: usize| {
            w.took[k] += clock.elapsed().as_secs_f64();
            clock = std::time::Instant::now();
        };
        let stones = w.stones(i);
        let lumps = w.lumps();
        let covered = w.covered();
        lap(w, 0);
        // (a plate covers the ground that it was a moment ago, and what sinks in the sea is out of sight before it is taken away)
        let begins = track.iter().zip(&stones).any(|(t, s)| s.on && s.state < 1.5 && !t.now.on || !s.on && t.now.on && t.now.place == 2);
        for (n, (t, s)) in track.iter_mut().zip(stones).enumerate() {
            step(&mut out, t, s, n, i, first, fps);
        }
        out.lava.most = out.lava.most.max(lumps.iter().filter(|l| l.flies()).count());
        lava.resize(lumps.len(), Default::default());
        for (n, ((was, moved), now)) in lava.iter_mut().zip(lumps).enumerate() {
            if i > first {
                out.lava.step(was, &now, moved, n, i, fps);
            }
            *was = now;
        }
        // has each that fell into the sea a splash? (the simulation makes it within a tenth of a second)
        if let Some(row) = w.splashes.filter(|_| out.sunk.iter().any(|s| !s.splash && i - s.frame < 9)) {
            let cells = w.scene.state(0, row, 1);
            for s in out.sunk.iter_mut().filter(|s| !s.splash && i - s.frame < 9) {
                let when = s.frame as f32 / fps;
                s.splash = cells.iter().any(|c| (c[2] - when).abs() < 0.15 && (c[0] - s.at[0]).hypot(c[1] - s.at[2]) < 0.06);
            }
        }
        if !tiles.is_empty() && !begins {
            // what moves uncovers a strip as long as a tile and as wide as it moved: as wide as the quickest stone there did
            let mut quick = vec![0f32; covered.len()];
            let stones = track.iter().filter(|t| t.now.seen()).filter_map(|t| Some((t.now.p, t.moved?.0, 0.8 * t.now.area.sqrt() + 32.0)));
            for (p, m, r) in stones.chain(lava.iter().filter(|l| l.0.seen()).filter_map(|l| Some((l.0.p, l.1?, 2.0 * l.0.wide() + 32.0)))) {
                let at = |v: f32, half: f32, most: usize| (((v + half) / 64.0).max(0.0) as usize).min(most - 1);
                let rows = covered.len() / grid;
                for y in at(p[1] - r, 720.0, rows)..=at(p[1] + r, 720.0, rows) {
                    for x in at(p[0] - r, 1280.0, grid)..=at(p[0] + r, 1280.0, grid) {
                        quick[y * grid + x] = quick[y * grid + x].max(m[0].hypot(m[1]));
                    }
                }
            }
            let jump: f32 = covered
                .iter()
                .zip(&tiles)
                .zip(&quick)
                .enumerate()
                .filter(|(k, _)| k % grid > 0 && k % grid < grid - 1) // (the picture's own sides)
                .map(|(_, ((a, b), q))| ((a - b).abs() - 64.0 * (1.5 + 1.5 * q)).max(0.0))
                .sum();
            if jump > 0.0 {
                out.jumps.push((i, jump));
            }
        }
        tiles = covered;
        out.frames += 1;
        if w.points.is_some() {
            lap(w, 2);
            let said = w.sprays(i);
            lap(w, 1);
            // how many kicks are new: so many places the others have moved up
            let now = w.kicks(i);
            let turn = kicks.first().and_then(|last| now.iter().position(|k| k == last)).unwrap_or(0);
            kicks = now;
            if !before.is_empty() {
                sprays(&mut kinds, &mut follow, &before, &said, i, turn, &mut turned, fps);
            }
            before = said;
        }
        lap(w, 2);
    }
    let whole = w.broken();
    out.never = track.iter().zip(&w.breaks).filter(|(t, b)| b.1 <= whole - 1e-3 && t.now.state == 0.0 && t.born.is_none()).count();
    if last.saturating_sub(drops.last().copied().unwrap_or(0)) < 30 * f.fps {
        out.never = 0; // (the last of a break come down half a minute later)
    }
    out.flew = track.iter().filter(|t| t.alone.is_some()).count();
    out.sunk.iter_mut().for_each(|s| s.great = w.hearts.contains(&s.who));
    let blasts: Vec<f64> = (1..f.n).filter(|&i| motion::drops_at(f, i)[0] > motion::drops_at(f, i - 1)[0]).map(|i| i as f64 / f64::from(fps)).collect();
    for (who, t) in track.iter().enumerate() {
        let (Some(low), Some((alone, size))) = (t.low, t.alone) else { continue };
        let went = f64::from(t.now.went);
        // (the first rock of a break goes on the drop's own frame, or a tick before it)
        let Some(after) = blasts.iter().rev().map(|d| went - d).find(|after| *after > -0.05) else { continue };
        let (top, frame, p) = t.top;
        if after > LATE && top - low > CLIMBS {
            out.late.push(Climb { who, went, after, alone, up: top - low, top: frame, p, size, area: t.most, great: w.hearts.contains(&who) });
        }
    }
    out.late.sort_by(|a, b| b.size.total_cmp(&a.size));
    kinds.iter_mut().for_each(|k| k.seen /= out.frames.max(1) as f64);
    (out, kinds)
}

/// One stone, one frame on.
fn step(out: &mut Stones, t: &mut Track, s: Stone, n: usize, i: usize, first: usize, fps: f32) {
    let was = t.now;
    t.now = s;
    let fault = |much: f32, s: &Stone| Fault { frame: i, who: n, much, state: (was.state, t.now.state), gap: s.gap, p: s.p };
    if was.seen() && was.flies() && was.area > 2.0 && (!s.on || s.area < 0.1 * was.area) && (!s.on || s.seen()) {
        // into the lava or the sea it may go
        let sinks = was.place > 0 && was.gap < 0.6 * was.size + 0.03;
        if !sinks {
            out.vanished.push(fault(was.area, &was));
        }
    }
    if !s.on {
        (t.moved, t.air) = (None, 0);
        return;
    }
    if i > first && !was.on && (s.state >= 1.5 || was.state >= 0.5) && s.seen() && s.gap > 0.06 && s.area > 2.0 {
        out.appeared.push(fault(s.area, &s));
    }
    if t.born.is_none() && i > first {
        t.low = Some(s.at[1]);
    }
    if s.state < 2.0 {
        t.low = t.low.map(|low| low.min(s.at[1]));
    }
    if s.at[1] > t.top.0 || t.born.is_none() {
        t.top = (s.at[1], i, s.p);
    }
    if s.seen() {
        t.most = t.most.max(s.area);
    }
    t.born.get_or_insert(i);
    if s.state > 3.9 && s.state < 4.9 && was.on && was.state < 3.9 {
        out.sunk.push(Fall { frame: i, who: n, great: false, at: s.held, far: s.far, p: s.p, size: s.size, pace: was.pace, splash: false });
    }
    let popped = was.on && (s.size - was.size).abs() > 0.08 * s.size.max(was.size);
    if popped && s.seen() && s.flies() {
        out.popped.push(fault((s.area - was.area).abs(), &s));
    }
    if s.state >= 2.0 && t.alone.is_none() {
        t.alone = Some((i, was.size.max(s.size)));
    }
    // in the air: how it goes, and how that changes
    if s.flies() && was.on && was.flies() {
        t.air += 1;
        let m = [s.p[0] - was.p[0], s.p[1] - was.p[1]];
        let pace = m[0].hypot(m[1]);
        if s.seen() && !popped {
            if let Some((old, at)) = t.moved.filter(|m| i - m.1 < 4) {
                let jolt = (m[0] - old[0]).hypot(m[1] - old[1]);
                if jolt > JOLT {
                    out.jolted.push(Fault {
                        frame: i,
                        who: n,
                        much: jolt,
                        state: (if i - at > 1 { was.state.floor() - 0.01 } else { was.state }, s.state),
                        gap: s.gap,
                        p: s.p,
                    });
                }
            }
            t.moved = Some((m, i));
            if s.state >= 2.0 && s.state < 4.0 {
                out.speed.put(pace * fps);
            }
        }
        if s.state >= 2.0 && was.state >= 2.0 && s.state < 4.0 {
            t.ring[i % RING] = s.held;
            let since = i - t.alone.map_or(i, |a| a.0);
            if t.air > RING && since > RING {
                let y = |back: usize| t.ring[(i + RING - back) % RING][1];
                let a = (y(0) - 2.0 * y(SPAN) + y(2 * SPAN)) * (fps / SPAN as f32).powi(2);
                if since as f32 > 0.5 * fps + RING as f32 { out.falls.put(a) } else { out.pushed.put(a) }
            }
        } else {
            t.air = 0;
        }
        // its speed over the ground, which its weight does not touch
        let since = i - t.born.unwrap();
        let over = (s.at[0] - was.at[0]).hypot(s.at[2] - was.at[2]) * fps;
        if !popped && since as f32 <= 0.8 * fps && over > t.peak.0 && !t.judged {
            t.peak = (over, i);
        }
        if !t.judged && t.peak.0 > 0.05 && i as f32 >= t.peak.1 as f32 + 0.3 * fps && !popped {
            t.judged = true;
            out.lost.put(1.0 - over / t.peak.0);
        }
    } else {
        (t.moved, t.air) = (None, 0);
    }
    // on the ground
    if s.state >= 2.0 && s.state < 4.0 {
        let flew = t.alone.is_some_and(|a| i - a.0 > 10);
        if !t.weighed && flew && (!s.flies() || i - t.alone.unwrap().0 > (3.0 * fps) as usize) {
            t.weighed = true;
            let whole = f64::from(t.alone.unwrap().1).powi(3);
            let left = f64::from(s.size).powi(3);
            out.volume.0 += whole;
            out.volume.1 += left.min(whole);
            out.shrunk.put((1.0 - left / whole.max(1e-12)).max(0.0) as f32);
        }
        if !s.flies() && flew {
            t.landed = true;
        }
        let near = t.landed && (s.gap < 0.25 * s.size || s.state.fract() > 0.2) && s.place == 0;
        if near && s.seen() {
            let hides = s.under > 0.5;
            out.hidden.1 += 1;
            out.hidden.0 += usize::from(hides);
            if t.hides.is_some_and(|h| h != hides) {
                out.blinks += 1;
            }
            t.hides = Some(hides);
        } else {
            t.hides = None;
        }
    }
}

const fn number(k: usize) -> usize {
    k * POINT_SAYS
}

/// All points, one frame on. turn: how many places a kick has moved up since the frame before; turned: since the first.
fn sprays(kinds: &mut [Sprays], follow: &mut [Vec<Follow>], before: &[f32], now: &[f32], i: usize, turn: usize, turned: &mut usize, fps: f32) {
    let so_far = *turned;
    // (each kind on a thread of its own)
    *turned += std::thread::scope(|s| {
        let all: Vec<_> = kinds.iter_mut().zip(follow).map(|(kind, follow)| s.spawn(move || kind.on(follow, before, now, i, turn, so_far, fps))).collect();
        all.into_iter().map(|t| t.join().expect("a kind of point")).max().unwrap_or(0)
    });
}

impl Sprays {
    /// Its points, one frame on: how many places its kicks have moved up.
    fn on(&mut self, follow: &mut [Follow], before: &[f32], now: &[f32], i: usize, turn: usize, turned: usize, fps: f32) -> usize {
        let kind = self;
        let (bright, light) = (|v: &[f32]| v[3], |v: &[f32]| v[2]);
        let inside = |v: &[f32]| v[0].abs() < 1280.0 && v[1].abs() < 720.0;
        let Class { ref name, from, count, places } = kind.class;
        if name == "bolts" || name == "houses" {
            return 0;
        }
        let lies = name == "landed"; // (lights on the ground, drawn a little before it)
        let flies = |v: &[f32]| v[8] < 0.5 && !lies;
        let a = &before[number(from)..number(from + count)];
        let b = &now[number(from)..number(from + count)];
        // Does a kick move up a place when another comes? Whichever makes less of a jump.
        let mut shift = 0;
        if places > 0 && turn > 0 {
            let jump = |s: usize| -> f64 {
                let both = (0..count).step_by(7).filter(|k| k % places + s < places).filter_map(|k| {
                    let (u, v) = (&a[number(k)..number(k + 1)], &b[number(k + s)..number(k + s + 1)]);
                    (bright(u) > 0.01 && bright(v) > 0.01).then(|| f64::from((u[0] - v[0]).hypot(u[1] - v[1])).min(60.0))
                });
                let (sum, n) = both.fold((0.0, 0usize), |(s, n), d| (s + d, n + 1));
                if n == 0 { 1e9 } else { sum / n as f64 }
            };
            if jump(turn) < jump(0) {
                shift = turn;
            }
        }
        let later = |k: usize| if places == 0 || shift == 0 { Some(k) } else { (k % places + shift < places).then_some(k + shift) };
        let earlier = |k: usize| if places == 0 || shift == 0 { Some(k) } else { (k % places >= shift).then(|| k - shift) };
        let (mut all, mut cut, mut came, mut seen, mut lay, mut doused) = (0.0f64, (0usize, 0.0f64), (0usize, 0.0f64), 0usize, 0.0f64, (0usize, 0.0f64));
        for k in 0..count {
            let u = &a[number(k)..number(k + 1)];
            if bright(u) > SEEN && inside(u) {
                // (by its light in all: a dot that becomes a streak is dimmer at every place, and not gone)
                let left = later(k).map_or(0.0, |q| light(&b[number(q)..number(q + 1)]));
                if !flies(u) {
                    if u[8] < 1.5 {
                        lay += f64::from(light(u));
                        if left < 0.3 * light(u) {
                            doused = (doused.0 + 1, doused.1 + f64::from(light(u)));
                        }
                    }
                    continue;
                }
                all += f64::from(light(u));
                if left < 0.3 * light(u) {
                    cut = (cut.0 + 1, cut.1 + f64::from(light(u)));
                    // (of each frame the first two, of at most so many frames)
                    if cut.0 <= 2 && kind.some.len() < 400 {
                        kind.some.push((i, from + k));
                    }
                }
            }
        }
        for k in 0..count {
            let v = &b[number(k)..number(k + 1)];
            if bright(v) > SEEN {
                seen += 1;
                if flies(v) && inside(v) {
                    kind.flying += 1;
                    kind.half += usize::from(v[10] > 1.5);
                    let had = earlier(k).map_or(0.0, |q| light(&a[number(q)..number(q + 1)]));
                    if had < 0.3 * light(v) {
                        came = (came.0 + 1, came.1 + f64::from(light(v)));
                    }
                }
            }
        }
        kind.seen += seen as f64;
        kind.light += all;
        kind.cut += cut.1;
        kind.came += came.1;
        kind.cuts += cut.0;
        kind.lay += lay;
        kind.doused += doused.1;
        if doused.0 > 0 {
            kind.dark.push((i, doused.0, doused.1 as f32, (doused.1 / lay.max(1e-9)) as f32));
        }
        if cut.0 > 0 {
            kind.worst.push((i, cut.0, cut.1 as f32, (cut.1 / all.max(1e-9)) as f32));
        }
        if came.0 > 0 {
            kind.sudden.push((i, came.0, came.1 as f32, (came.1 / all.max(1e-9)) as f32));
        }
        // a few of them, followed on their way
        let steps = if places == 0 { FEW } else { FEW * places };
        for k0 in (0..count).step_by(steps) {
            for j in 0..places.max(1) {
                let k = k0 + j;
                if k >= count {
                    break;
                }
                let total = turned + shift;
                let own = if places == 0 { k0 / steps } else { k0 / steps * places + (j + places - total % places) % places };
                let v = &b[number(k)..number(k + 1)];
                let x = &mut follow[own];
                let goes_on = earlier(k).is_some_and(|q| {
                    let u = &a[number(q)..number(q + 1)];
                    light(u) > 0.0 && (u[4] - v[4]).hypot(u[6] - v[6]) + (u[5] - v[5]).abs() < 0.35
                });
                if light(v) <= 0.0 || v[10] % 2.0 < 0.5 {
                    *x = Follow { age: 1, ..Follow::default() }; // (it is not there: what comes next is its first frame)
                    continue;
                }
                if !goes_on && x.age > 1 {
                    *x = Follow { age: 1, ..Follow::default() };
                }
                x.age += usize::from(x.age > 0);
                x.air = if flies(v) { x.air + 1 } else { 0 };
                x.ring[i % RING] = [v[4], v[5], v[6]];
                let back = |n: usize| x.ring[(i + RING - n) % RING];
                let over = |a: [f32; 3], b: [f32; 3], n: usize| (a[0] - b[0]).hypot(a[2] - b[2]) * fps / n as f32;
                if x.age == 4 {
                    x.fast = over(back(0), back(2), 2);
                } else if x.age == 4 + (0.3 * fps) as usize && x.fast > 0.03 {
                    kind.lost.put(1.0 - over(back(0), back(2), 2) / x.fast);
                }
                if x.air > RING && (x.age as f32 > 0.5 * fps || x.age == 0) {
                    if bright(v) > SEEN
                        && let Some(q) = earlier(k)
                    {
                        kind.speed.put((v[0] - a[number(q)]).hypot(v[1] - a[number(q) + 1]) * fps);
                    }
                    kind.falls.put((back(0)[1] - 2.0 * back(SPAN)[1] + back(2 * SPAN)[1]) * (fps / SPAN as f32).powi(2));
                }
                if !x.seen && bright(v) > SEEN {
                    x.seen = true;
                    kind.first.put(v[9] * 105.0);
                }
            }
        }
        shift
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_s_own_names_are_read() {
        let src = "const int A = 12 * 6500, B = 8 * 900 + 4;     // const int NO = 1\nconst float G = 0.085, Q = 1.10;\nconst int WAY = 896, TWIG = 40, BOLT = WAY + 14 * 144 + 28 * TWIG;\n";
        let n = Names::of(src);
        assert_eq!((n.get("A"), n.get("B"), n.get("BOLT"), n.get("NO")), (Some(78000.0), Some(7204.0), Some(4032.0), None));
        assert_eq!((n.get("G"), n.get("Q")), (Some(0.085), Some(1.10)));
    }

    #[test]
    fn the_outline_of_a_square_with_points_inside() {
        let mut p = [[0.0, 0.0], [2.0, 0.0], [1.0, 1.0], [2.0, 2.0], [0.0, 2.0], [0.5, 1.5]];
        assert!((outline(&mut p) - 4.0).abs() < 1e-6);
    }

    /// Every kind of point the look has is named, in order.
    #[test]
    fn volcano_names_its_points_and_rows() {
        let src = include_str!("../../../shaders/scenes/volcano.glsl");
        let n = Names::of(src);
        let particles = src.split("\"particles\": ").nth(1).unwrap().split(',').next().unwrap().trim().parse().unwrap();
        let c = classes(&n, particles).unwrap();
        assert_eq!(c[0].name, "fountain");
        for name in ["ROCKS", "PIECES", "AT_PIECE", "AT_SIZE", "AT_BLOCK", "CELLS"] {
            assert!(n.get(name).is_some(), "{name}");
        }
    }
}
