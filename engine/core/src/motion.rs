//! What the drum hits and the drops do to the picture, frame by frame: the hit table, the push on a flying camera, the wind-up
//! before a kick, the looks' clocks, the disc's radius, how big a moment is. numpy's precision throughout (a table row is float32,
//! a whole number minus a float32 stays float32, an array of whole numbers minus a float32 is float64), so that a picture comes
//! out as it was when the owner approved it.

use crate::analysis::beats::Beats;
use crate::analysis::project::Features;
use crate::analysis::{FINE, HIST, RATE, frame_at, frames_at};
use crate::np;

/// Rings the shaders can be handed each frame (u_hits).
pub const HITS: usize = 8;
/// Kicks they can be handed (u_beats); the array's size in common.glsl must agree.
pub const BEATS: usize = 12;
/// A kick closer than this to the next one is drawn quicker (hit_table).
pub const RUN_GAP: f64 = 0.25;
/// The badge's wind-up before a beat kick in a groove or a drop: this share of that kick's swell ...
pub const DIP: f64 = 0.15;
/// ... eased in over this long before the kick (dip_at).
pub const DIP_LEAD: f64 = 0.07;
/// u_clock_ago: a look's clock now and at 32 moments before, 8 history rows apart.
pub const CLOCK_AGO: usize = 33;
/// The musical clock's pace in a calm passage (the analysis: 0.4 + 1.2 x energy).
pub const FLOW_SLOWEST: f64 = 0.4;

/// t clipped to 0..1, then t t (3 - 2 t).
pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// smooth() in float32.
pub fn smooth32(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0f32 - 2.0f32 * t)
}

/// How big the moment is, 0..1: what every kick reaction is multiplied by. Almost nothing in a quiet passage, a quarter in a loud
/// groove, everything inside a drop. The only copy of this ramp; the engine multiplies it by the song's own size (song_gain) and
/// the shaders get the product as u_big.
pub fn hit_gain(energy: f64, drop: f64) -> f64 {
    let t = ((energy - 0.35) / 0.55).clamp(0.0, 1.0);
    0.04 + 0.22 * t * t * (3.0 - 2.0 * t) + 0.74 * drop
}

/// A whole song's size, 0.35..1, from its place on the catalogue's energy scale (mood::place): a calm song's drop is not an intense
/// song's drop. 1 when the mood is not known.
pub fn song_gain(mood: Option<(f64, f64)>) -> f64 {
    mood.map_or(1.0, |m| 0.35 + 0.65 * m.0)
}

/// How smooth a song's hits are drawn, 0..1, from its place on the catalogue's energy scale: a calm song's beats are slow broad
/// swells of light, an intense song's are crisp rings. 0 when the mood is not known. (The owner: "songs without any kick drums or
/// punchy bass can have smoother rings to reflect the smoother bass and beats", "visuals should match mood/energy".)
pub fn song_soft(mood: Option<(f64, f64)>) -> f64 {
    let Some(m) = mood else { return 0.0 };
    let t = ((m.0 - 0.12) / 0.43).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The first frame of the drop that began last at or before frame i when it is a soft one (no ring); None when it is a main drop,
/// or before the first drop. In frames, the drops' own (Features::events: each on its nearest frame): a start kept in seconds and
/// rounded up (2:24.867 is frame 8692, 144.8667 s) came after its own first frame, which then flashed in full (the owner, of a soft
/// drop added to Unseen (Halloween Edition): "extra flashy").
pub fn soft_drop_start(f: &Features, i: usize) -> Option<usize> {
    let (a, _, main) = f.events.iter().filter(|e| e.0 <= i).max()?;
    if *main { None } else { Some(*a) }
}

/// The frames of the drops that get a ring: the song's main drops, each on the very frame its impact is on. Which drops are main is
/// decided where the drops are found (analysis::drops::drops_from), or by the owner's list (config.toml [drops]). A soft drop, the
/// same drop back after a short break, a pre-drop, a step up inside a drop, has its flash and no ring. The 38 songs have 0 to 3 main
/// drops each.
pub fn ring_drops(f: &Features) -> Vec<usize> {
    let mut v: Vec<usize> = f.events.iter().filter(|e| e.2).map(|e| e.0).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The song's main drops as frame i sees them, for a look that each of them changes for good (u_drops): how many there have been, how many seconds ago the
/// last one began (99: none yet), how many the whole song has, in how many seconds the next one begins (99: none any more). Soft ones do not count.
pub fn drops_at(f: &Features, i: usize) -> [f64; 4] {
    let all = ring_drops(f);
    let been = all.partition_point(|&d| d <= i);
    let apart = |d: &usize| i.abs_diff(*d) as f64 / f.fps as f64;
    [been as f64, all[..been].last().map_or(99.0, apart), all.len() as f64, all.get(been).map_or(99.0, apart)]
}

/// One row of the hit table: frame, amp, ring, soft, size, zoom, snap, wind (hit_table says what each is).
pub type Row = [f32; 8];

/// One row per drum hit of the song (Features::hits), and what each does to the picture:
///
/// - amp: what the hit is worth to the light (u_kick: the glow, the bloom pump, the colour fringe, each world's flares), 0..1: its
///   kick's jump (the low end's rise against the song's heaviest kicks; a snare, a clap or a stab nothing). It used to be every hard
///   hit at full strength; the owner: "the brightness hits should follow the same logic as the badge zoom hits", and "less intense
///   normal kick brightness changes". It keeps the jump alone: zoom's beat weighting below is the camera's, not the light's.
/// - ring: how bright its ring is, and for all rows but one per main drop that is 0. A song has one big ring per main drop
///   (ring_drops), born on the very frame of the drop's impact, as bright as the song is big: on the hit on that frame when there is
///   one (the finder starts a drop on its kick, to the frame), else on a row of its own there (frame, light, ring, softness and size
///   only: no camera kick, no push, no badge pulse; a drum within 0.05 s lends it its softness and keeps its own time and weight).
///   Every other hit is brightness only: u_kick's work. The owner got there in four steps: rings on every kick were "too much"
///   outside drops; faint ones were still "distracting"; bright ones on every hard hit of a drop were too many; "we should only have
///   one big kick ring per drop ... and make sure it plays on an actual kick on the drop, sometimes it plays on a sound before the
///   actual drop". It used to go to the strongest hit within 0.05 s, one or two frames off a pinned drop's impact (14 of 76 main
///   drops).
/// - soft: how smooth the hit is drawn, 0 crisp .. 1 a slow broad swell: a hit without punch is soft, and so is every hit of a calm
///   song (song_soft). The hit that carries a drop's ring is at least as soft as ring_soft asks (a world's meta "ring_soft": its
///   ring slow and broad, its kicks as crisp as the song's. Eclipse, skyline: "softer and slower, similar to the clouds one").
/// - size: 1.8 for the drop's ring (it goes that much further than x = 1), else 1.
/// - zoom: what the hit is worth to the camera (the zoom-in, the badge's swell, a flying world's push), 0..1. Only a kick moves it (a
///   low-end jump of 6 dB or more; a snare, a clap or a synth stab is nothing), on a sliding scale: its strength is 45 % its jump
///   (the low end's rise over what was sounding, against the song's heaviest kicks) and 55 % how loud its low end is against the
///   song's loudest kicks, and a kick on the song's beat weighs 0.4 + 0.6 strength, one off it (a fill, a ghost note) 0.85 strength.
///   The jump alone made a kick out of a pause (15-21 dB) the only one to show: a kick in a steady beat rises 7-12 dB over the one
///   before and weighed a fifth of it. The owner: "beat kicks are arguably more important for the zoom kick force feeling. the songs
///   loudest kicks should be the biggest for sure, but a sliding scale"; before that, "lighter beats shouldn't have the same weight
///   as heavier beats".
/// - snap: how long the camera's kick lasts, as a share of the usual: 1, or less for a kick the next one follows within RUN_GAP (down
///   to a fifth at a run's quickest), so that in a run of kicks (a double bass drum, a fill) the camera comes back between them and
///   every kick shows at its full weight. The light keeps its usual length, so a run is a steady glow, not a flicker (at most 3
///   flashes a second).
/// - wind: 1 when the badge may wind up before this kick (dip_at): a kick on the beat with room before it (the camera's kick before it
///   at least RUN_GAP earlier); else 0.
pub fn hit_table(f: &Features, song: f64, soft: f64, ring_soft: f64) -> Vec<Row> {
    let h = &f.hits;
    let mut opens = vec![false; h.len()];
    let mut alone: Vec<(usize, f64)> = Vec::new();
    for fa in ring_drops(f) {
        let exact: Vec<usize> = (0..h.len()).filter(|&i| h[i][0] == fa as f32).collect();
        if !exact.is_empty() {
            let best = exact.iter().copied().fold(exact[0], |b, i| if h[i][1] > h[b][1] { i } else { b });
            opens[best] = true;
        } else {
            let lim = (0.05 * f.fps as f64) as f32;
            let near: Vec<usize> = (0..h.len()).filter(|&i| (h[i][0] - fa as f32).abs() <= lim).collect();
            let p = if near.is_empty() {
                1.0
            } else {
                let best = near.iter().copied().fold(near[0], |b, i| if h[i][1] > h[b][1] { i } else { b });
                f64::from(h[best][2])
            };
            alone.push((fa, p));
        }
    }
    let ring_w = 1.25 * (0.45 + 0.55 * song);
    let soft_max = if soft > ring_soft { soft } else { ring_soft };
    let rings: Vec<Row> = alone.iter().map(|&(fa, p)| [fa as f32, 1.0, ring_w as f32, (1.0 - p * (1.0 - 0.8 * soft_max)) as f32, 1.8, 0.0, 1.0, 0.0]).collect();
    if h.is_empty() {
        return rings;
    }
    let mut tab = hit_rows(f, &opens, song, soft, ring_soft, ring_w);
    if !rings.is_empty() {
        tab.extend(rings);
        // in time order, a stable sort (a ring's row never shares a hit's frame)
        tab.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
    }
    tab
}

/// hit_table's rows of the drum hits themselves, the hits that carry a drop's ring marked (opens). Every decision about a hit (on the
/// beat or not, a kick under the bass, how heavy, a run, room for a wind-up) is made from its own moment (Features::hit_ticks, at
/// FINE) and the analysis' own 60 Hz bass, so it is the same at every frame rate; only where it lands and how its easing is sampled
/// are the video's (docs/AUDIO_TIMING_REVIEW.md 4).
fn hit_rows(f: &Features, opens: &[bool], _song: f64, soft: f64, ring_soft: f64, ring_w: f64) -> Vec<Row> {
    let h = &f.hits;
    let m = h.len();
    let fr: Vec<f32> = h.iter().map(|r| r[0]).collect();
    let punch: Vec<f32> = h.iter().map(|r| r[2]).collect();
    let mut kk: Vec<f32> = h.iter().map(|r| r[3]).collect();
    let t: Vec<f64> = f.hit_ticks.iter().map(|&q| q as f64 / FINE as f64).collect();
    let positive: Vec<f32> = kk.iter().copied().filter(|&v| v > 0.0).collect();
    let heavy = if positive.is_empty() {
        0.65
    } else {
        let p = f64::from(np::percentile(&positive, 90.0));
        if p > 0.65 { p } else { 0.65 }
    };
    // Where the beat is not known (no steady tempo, or a stretch of a moving one with no clear beat) every kick counts as on it.
    let on: Vec<bool> = t.iter().map(|&x| f.beats.offset(x).is_none_or(|d| d.abs() < 0.05)).collect();
    // A kick under a loud bass: on the beat, its 90-250 Hz punch rising at least 15 dB and dying at least 12 within 0.2 s (the
    // hit's attack and decay), though the low band hardly rises. Weighed by its punch on the kick column's scale: 15 dB the least,
    // 30 dB as a 13 dB jump. Off the beat a punch like that is as often a bass stab: not counted.
    for i in 0..m {
        if kk[i] <= 0.0 && on[i] && h[i][4] >= 15.0 && h[i][5] >= 12.0 {
            kk[i] = 0.40f32 + 0.50f32 * ((h[i][4] - 15.0f32) / 15.0f32).clamp(0.0, 1.0);
        }
    }
    let span32 = (heavy - 0.40) as f32;
    let mut jump: Vec<f32> = kk.iter().map(|&k| ((k - 0.40f32) / span32).clamp(0.0, 1.0)).collect();
    // how loud the kick's low end is: the bass's peak in the 0.1 s from the kick, at RATE from its own tick
    let bass = &f.heard.s.bass;
    let span = ((0.1 * RATE as f64).round_ties_even() as usize).max(1);
    let peak: Vec<f64> = f
        .hit_ticks
        .iter()
        .map(|&q| {
            let a = (frames_at(q, FINE, RATE) as usize).min(bass.len() - 1);
            bass[a..(a + span).min(bass.len())].iter().map(|&v| f64::from(v)).fold(f64::NEG_INFINITY, f64::max)
        })
        .collect();
    let kicked: Vec<f64> = (0..m).filter(|&i| kk[i] > 0.0).map(|i| peak[i]).collect();
    let reference = if kicked.is_empty() { 1.0 } else { np::percentile(&kicked, 95.0) };
    let loud: Vec<f64> = peak.iter().map(|&p| (p / reference.max(1e-6)).clamp(0.0, 1.0)).collect();
    let strength: Vec<f64> = (0..m).map(|i| f64::from(0.45f32 * jump[i]) + 0.55 * loud[i]).collect();
    let mut zoom: Vec<f64> = (0..m).map(|i| if kk[i] > 0.0 { if on[i] { 0.40 + 0.60 * strength[i] } else { 0.85 * strength[i] } } else { 0.0 }).collect();
    // A run of quick kicks (under 0.2 s apart, three or more: a double bass drum) is played evenly, but each kick's low end rises
    // little over the tail of the one before, so it measures light. In a run every kick is at least 60 % of the run's strongest, so
    // all of them are seen: the camera's weights, and the light's.
    let runs = |w: &[f64]| -> Vec<Vec<usize>> {
        let kicks: Vec<usize> = (0..m).filter(|&i| w[i] > 0.0).collect();
        if kicks.len() <= 2 {
            return Vec::new();
        }
        let mut out = vec![vec![kicks[0]]];
        for p in kicks.windows(2) {
            if t[p[1]] - t[p[0]] >= 0.2 {
                out.push(Vec::new());
            }
            out.last_mut().unwrap().push(p[1]);
        }
        out
    };
    for run in runs(&zoom) {
        if run.len() >= 3 {
            let top = run.iter().map(|&i| zoom[i]).fold(f64::NEG_INFINITY, f64::max) * 0.6;
            for &i in &run {
                if top > zoom[i] {
                    zoom[i] = top;
                }
            }
        }
    }
    let jump64: Vec<f64> = jump.iter().map(|&v| f64::from(v)).collect();
    for run in runs(&jump64) {
        if run.len() >= 3 {
            let top = 0.6f32 * run.iter().map(|&i| jump[i]).fold(f32::NEG_INFINITY, f32::max);
            for &i in &run {
                if top > jump[i] {
                    jump[i] = top;
                }
            }
        }
    }
    let amp: Vec<f32> = (0..m).map(|i| if opens[i] { 1.0 } else { jump[i] }).collect();
    let mut snap = vec![1.0f64; m];
    let kicks: Vec<usize> = (0..m).filter(|&i| zoom[i] > 0.0).collect();
    for p in kicks.windows(2) {
        snap[p[0]] = ((t[p[1]] - t[p[0]]) / RUN_GAP).clamp(0.2, 1.0);
    }
    let mut wind = vec![0.0f64; m];
    for (k, &i) in kicks.iter().enumerate() {
        let room = k == 0 || t[i] - t[kicks[k - 1]] >= RUN_GAP;
        wind[i] = f64::from(u8::from(on[i] && room));
    }
    let soft_max = if soft > ring_soft { soft } else { ring_soft };
    (0..m)
        .map(|i| {
            let mut sm = 1.0f32 - punch[i] * (1.0 - 0.8 * soft) as f32;
            if opens[i] {
                let alt = 1.0f32 - punch[i] * (1.0 - 0.8 * soft_max) as f32;
                if alt > sm {
                    sm = alt;
                }
            }
            [fr[i], amp[i], if opens[i] { ring_w as f32 } else { 0.0 }, sm, if opens[i] { 1.8 } else { 1.0 }, zoom[i] as f32, snap[i] as f32, wind[i] as f32]
        })
        .collect()
}

/// How far the kicks have pushed a flying camera, per frame (u_kick_push): the badge's swell (hits_at's camera impulse: each kick as
/// heavy as it is against the song's heaviest, a snare, a clap or a stab nothing), times how big the moment is as the badge takes it
/// (0.25 + 0.75 big: a quarter in a calm part, all of it in a drop), added up over the song, in seconds of full swell. A world that
/// flies on adds it to its travel: a quick surge on each kick that eases off as the badge settles, weighty in a drop and light in a
/// calm part (the owner, of Nebula: "biased towards the kicks and beats like the badge, so it feels weighty"; a step on every bass
/// onset jolted in calm parts).
pub fn kick_push(tab: &[Row], f: &Features, song: f64) -> Vec<f32> {
    let (n, fps) = (f.n, f.fps as f64);
    let mut zoom = vec![0f64; n];
    for r in tab {
        let (fr, sm, zw, snap) = (r[0], r[3], r[5], r[6]);
        if zw <= 0.0 {
            continue;
        }
        let a = (f64::from(fr).ceil() as i64).max(0) as usize;
        let b = n.min((fr + (2.2 * fps) as f32) as usize + 1); // fr + 2.2 * fps: a float32 sum in numpy
        if a >= b {
            continue;
        }
        let tz = 0.09f32 * sm * snap;
        let tauz = (0.18f32 + 0.20f32 * sm) * snap;
        for (k, slot) in zoom[a..b].iter_mut().enumerate() {
            let age = ((a + k) as f64 - f64::from(fr)) / fps;
            let rise = if age >= f64::from(tz) { 1.0 } else { smooth((age + 1.0 / fps) / f64::from(tz + (1.0 / fps) as f32)) };
            let v = f64::from(zw) * rise * (-(age - f64::from(tz)).max(0.0) / f64::from(tauz)).exp();
            if v > *slot || v.is_nan() {
                *slot = v;
            }
        }
    }
    let (e, d) = (f.get("energy"), f.get("drop"));
    let mut sum = 0.0f64;
    (0..n)
        .map(|i| {
            let big = song * (0.04 + 0.22 * smooth((f64::from(e[i]) - 0.35) / 0.55) + 0.74 * f64::from(d[i]));
            sum += zoom[i] * (0.25 + 0.75 * big);
            (sum / fps) as f32
        })
        .collect()
}

/// The last kicks at frame i, newest first, for a look in which each of them sets something going that takes its time (u_beats): seconds since it, how
/// heavy it is (the camera's weight, 0..1), its number in the song, how much of its light the look has at that moment. No kick: 99 seconds.
pub fn beats_at(tab: &[Row], i: usize, fps: usize) -> [[f32; 4]; BEATS] {
    let mut out = [[99.0, 0.0, 0.0, 0.0]; BEATS];
    let until = tab.partition_point(|r| r[0] <= i as f32);
    for (row, (k, r)) in out.iter_mut().zip((0..until).rev().map(|k| (k, tab[k])).filter(|(_, r)| r[5] > 0.02)) {
        *row = [(i as f32 - r[0]) / fps as f32, r[5], k as f32, r[1]];
    }
    out
}

/// What the drum hits amount to at frame i: the kick impulse (u_kick), the rows of u_hits ([HITS, 4]: seconds since the hit, its
/// ring's brightness, how soft, its size; newest first) and the camera's impulse (the same shape, from each hit's zoom: only kicks, as
/// heavy as they are). A crisp hit's impulse jumps to its amp and decays in 0.18 s; a soft one swells over a tenth of a second and
/// takes twice as long to go.
///
/// hold: a world whose drop sends something further than a ring goes (meta "ring_hold", seconds: Cymatics' wave train, which must
/// leave the frame) keeps the newest drop's row that long, after the others. 0: none.
pub fn hits_at(tab: &[Row], i: usize, fps: usize, hold: f64) -> (f64, [[f32; 4]; HITS], f64) {
    let mut rows = [[0f32; 4]; HITS];
    for r in &mut rows {
        r[0] = 99.0;
    }
    let k1 = tab.partition_point(|r| r[0] <= i as f32);
    let (mut kick, mut zoom, mut n) = (0.0f64, 0.0f64, 0usize);
    let inv = (1.0 / fps as f64) as f32;
    for r in tab[k1.saturating_sub(40)..k1].iter().rev() {
        let (fr, amp, ring, sm, size, zw, snap) = (r[0], r[1], r[2], r[3], r[4], r[5], r[6]);
        let age = (i as f32 - fr) / fps as f32;
        if age > 2.2f32 {
            break;
        }
        let (ta, tau) = (0.09f32 * sm, 0.18f32 + 0.20f32 * sm);
        let rise = if age >= ta { 1.0 } else { f64::from(smooth32((age + inv) / (ta + inv))) };
        let x = if age - ta > 0.0 { age - ta } else { 0.0 };
        let env = rise * f64::from(np::exp32(-x / tau));
        if f64::from(amp) * env > kick {
            kick = f64::from(amp) * env;
        }
        if zw > 0.0 {
            let (tz, tauz) = (ta * snap, tau * snap);
            let risez = if age >= tz { 1.0 } else { f64::from(smooth32((age + inv) / (tz + inv))) };
            let xz = if age - tz > 0.0 { age - tz } else { 0.0 };
            let v = f64::from(zw) * risez * f64::from(np::exp32(-xz / tauz));
            if v > zoom {
                zoom = v;
            }
        }
        if ring > 0.003f32 && n < HITS && age < 1.25f32 * size {
            rows[n] = [age, ring, sm, size];
            n += 1;
        }
    }
    if hold > 0.0
        && n < HITS
        && k1 > 0
        && let Some(newest) = (0..k1).rev().find(|&j| tab[j][2] > 0.003f32)
    {
        let r = tab[newest];
        let age = (i as f32 - r[0]) / fps as f32;
        if age < hold as f32 && !rows[..n].iter().any(|x| x[0] == age) {
            rows[n] = [age, r[2], r[3], r[4]];
        }
    }
    (kick, rows, zoom)
}

/// How far the badge winds up before the next kick at frame i, 0..1 (times that kick's camera weight): over the DIP_LEAD before a
/// kick it may wind up before (hit_table's wind) it eases in, and on the kick's frame the swell starts from there. The contraction
/// before the hit makes the hit read stronger without making it bigger (the owner: "have it contract a tiny bit beforehand for that
/// noticeability", "for grooves and drops sequences"). The caller scales it by how loud the part is: grooves and drops only.
pub fn dip_at(tab: &[Row], i: usize, fps: usize, weights: Option<&[f32]>) -> f64 {
    if tab.is_empty() {
        return 0.0;
    }
    let k = tab.partition_point(|r| r[0] <= i as f32);
    for r in &tab[k..(k + 6).min(tab.len())] {
        let (fr, zw, wind) = (r[0], r[5], r[7]);
        let lead = (fr - i as f32) / fps as f32;
        if lead > DIP_LEAD as f32 {
            return 0.0;
        }
        if zw > 0.0 {
            if wind <= 0.5 {
                return 0.0;
            }
            let mut z = zw;
            if let Some(w) = weights {
                let j = fr as usize;
                let lo = (j as i64 - (RUN_GAP * fps as f64) as i64 + 1).max(0) as usize;
                if w[lo..j.min(w.len())].iter().any(|&v| v != 0.0) {
                    return 0.0;
                }
                z = w[j];
            }
            return f64::from(z * smooth32(1.0f32 - lead / DIP_LEAD as f32));
        }
    }
    0.0
}

/// The disc's radius this frame: it swells with the bass and the kick, as much as the moment is big. The only copy of this formula;
/// the shaders get its result as u_disc.z.
pub fn disc_radius(r0: f64, pulse: f64, bass: f64, kick: f64, zoom: Option<f64>, badge: Option<(f64, f64)>, dip: f64, big: f64) -> f64 {
    let mut swell = 0.045 * bass + 0.035 * zoom.unwrap_or(kick);
    if let Some((loud_part, b)) = badge {
        swell += loud_part * (b - swell);
    }
    swell -= 0.035 * DIP * dip;
    r0 * (1.0 + pulse * swell * (0.25 + 0.75 * big))
}

/// A look's own clock at every frame (u_clock): what its travelling things move on. Without a pace (scene meta "clock") it is the
/// musical clock (u_flow). With pace [a, b, c] it runs at a + b x the musical clock's pace while the song is not in a drop (that clock
/// runs 0.4 in a calm passage, 1.6 in the hardest), and at c inside a drop, easing from one to the other as the drop comes and goes.
/// The pace is summed, never multiplied into the time: a clock made that way cannot jump or run backwards when the music changes.
pub fn clock(f: &Features, pace: Option<(f64, f64, f64)>) -> Vec<f64> {
    let flow: Vec<f64> = f.get("flow").iter().map(|&v| f64::from(v)).collect();
    let Some((a, b, c)) = pace else { return flow };
    let n = flow.len();
    let rate: Vec<f64> = if n > 1 {
        (0..n)
            .map(|i| {
                let g = if i == 0 {
                    flow[1] - flow[0]
                } else if i == n - 1 {
                    flow[n - 1] - flow[n - 2]
                } else {
                    (flow[i + 1] - flow[i - 1]) / 2.0
                };
                g * f.fps as f64
            })
            .collect()
    } else {
        vec![FLOW_SLOWEST; n]
    };
    let drop = f.get("drop");
    let mut sum = 0.0;
    (0..n)
        .map(|i| {
            let k = smooth(f64::from(drop[i]));
            sum += ((a + b * rate[i]) * (1.0 - k) + c * k) / f.fps as f64;
            sum
        })
        .collect()
}

/// How far the clock `w` (one value a frame) stood behind frame i's, at CLOCK_AGO moments: frame i's own and every 8 rows of the
/// spectrum's history (2/15 s) before it, back through its 4.27 s. u_clock_ago: with it a shader finds how long ago something that
/// travels on the clock set out (common.glsl clock_age), and so the sound of that moment. Before the song's first frame the clock ran
/// at its slowest, as it does in silence.
pub fn clock_ago(w: &[f64], i: usize, fps: usize, slowest: f64) -> [f64; CLOCK_AGO] {
    let last = w.len() - 1;
    let now = w[i.min(last)];
    std::array::from_fn(|k| {
        let at = i as f64 - k as f64 * (HIST as f64 / (CLOCK_AGO - 1) as f64) * fps as f64 / RATE as f64;
        let kk = at.clamp(0.0, last as f64);
        let lo = kk.floor() as usize;
        let hi = (lo + 1).min(last);
        let then = w[lo] + (w[hi] - w[lo]) * (kk - lo as f64) + slowest * at.min(0.0) / fps as f64;
        now - then
    })
}

/// The i-th number of the Halton sequence in base b: where the sub-frames' jitter goes.
pub fn halton(mut i: usize, b: usize) -> f64 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f64;
        r += f * (i % b) as f64;
        i /= b;
    }
    r
}

/// The frame a hit row lands on, for a caller holding ticks.
pub fn frame_of_tick(q: i64, fps: usize) -> i64 {
    frame_at(q, FINE, fps)
}

#[allow(dead_code)]
fn _beats(_: &Beats) {}
