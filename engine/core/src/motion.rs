//! What the drum hits and the drops do to the picture, frame by frame (stviz/gl.py without its GL calls): the hit
//! table, kick push, hits_at, the wind-up, the looks' clocks, the disc's radius, how big a moment is. numpy's precision
//! throughout: a table row is float32, a Python int minus a float32 stays float32, an int array minus a float32
//! scalar is float64.

use crate::analysis::beats::Beats;
use crate::analysis::project::Features;
use crate::analysis::{FINE, HIST, RATE, frame_at, frames_at};
use crate::np;

pub const HITS: usize = 8;
pub const RUN_GAP: f64 = 0.25;
pub const DIP: f64 = 0.15;
pub const DIP_LEAD: f64 = 0.07;
pub const CLOCK_AGO: usize = 33;
pub const FLOW_SLOWEST: f64 = 0.4;

/// `_smooth` of a double: t clipped to 0..1, t t (3 - 2 t).
pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `_smooth` of a float32 (numpy keeps a float32 float32).
pub fn smooth32(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0f32 - 2.0f32 * t)
}

/// `hit_gain(energy, drop)`: how big the moment is, 0..1.
pub fn hit_gain(energy: f64, drop: f64) -> f64 {
    let t = ((energy - 0.35) / 0.55).clamp(0.0, 1.0);
    0.04 + 0.22 * t * t * (3.0 - 2.0 * t) + 0.74 * drop
}

/// `song_gain(mood)`: a whole song's size, 0.35..1; 1 when the mood is not known.
pub fn song_gain(mood: Option<(f64, f64)>) -> f64 {
    mood.map_or(1.0, |m| 0.35 + 0.65 * m.0)
}

/// `song_soft(mood)`: how smooth a song's hits are drawn, 0..1; 0 when the mood is not known.
pub fn song_soft(mood: Option<(f64, f64)>) -> f64 {
    let Some(m) = mood else { return 0.0 };
    let t = ((m.0 - 0.12) / 0.43).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// `soft_drop_start(f, i)`: the first frame of the drop that began last at or before frame i when it is a soft one.
pub fn soft_drop_start(f: &Features, i: usize) -> Option<usize> {
    let (a, _, main) = f.events.iter().filter(|e| e.0 <= i).max()?;
    if *main { None } else { Some(*a) }
}

/// `ring_drops(f)`: the frames of the main drops, each on its impact's frame.
pub fn ring_drops(f: &Features) -> Vec<usize> {
    let mut v: Vec<usize> = f.events.iter().filter(|e| e.2).map(|e| e.0).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// One row of the hit table: frame, amp, ring, soft, size, zoom, snap, wind (float32).
pub type Row = [f32; 8];

/// `hit_table(f, song, soft, ring_soft)`: one row per drum hit, the drops' rings among them.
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
    let on: Vec<bool> = t.iter().map(|&x| f.beats.offset(x).is_none_or(|d| d.abs() < 0.05)).collect();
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
    // a run of quick kicks: each at least 60 % of the run's strongest (the camera's weights, and the light's)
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

/// `kick_push(tab, f, song)`: how far the kicks have pushed a flying camera, per frame (u_kick_push).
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

/// `hits_at(tab, i, fps, hold)`: the kick impulse, the rows of u_hits ([HITS, 4], newest first) and the camera's impulse.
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

/// `dip_at(tab, i, fps, weights)`: how far the badge winds up before the next kick, 0..1.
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

/// `disc_radius(r0, pulse, u)`: the disc's radius this frame.
pub fn disc_radius(r0: f64, pulse: f64, bass: f64, kick: f64, zoom: Option<f64>, badge: Option<(f64, f64)>, dip: f64, big: f64) -> f64 {
    let mut swell = 0.045 * bass + 0.035 * zoom.unwrap_or(kick);
    if let Some((loud_part, b)) = badge {
        swell += loud_part * (b - swell);
    }
    swell -= 0.035 * DIP * dip;
    r0 * (1.0 + pulse * swell * (0.25 + 0.75 * big))
}

/// `clock(f, pace)`: a look's own clock at every frame (u_clock): the musical clock (u_flow) without a pace.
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

/// `clock_ago(w, i, fps, slowest)`: how far the clock stood behind frame i's, at CLOCK_AGO moments 8 history rows
/// apart.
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

/// `_halton(i, b)`.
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
