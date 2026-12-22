//! What the music does to Voltage's electricity (shaders/scenes/voltage.glsl), worked out once a song.
//!
//! A discharge has a life: it strikes, holds for as long as the music feeds it, lets go and cools. A shader sees one frame and
//! remembers nothing, so those lives are written out here: a block of vec4s for every frame (u_discharge). Nothing is added to the
//! song. It all comes from its own drum hits, drops, loudness and spectrum.
//!
//! Everything is worked out on the analysis' own ticks (RATE, 60 a second) and read at each video frame's moment. A Draft and a High
//! render show the same strikes, and a seek, a still or an export can start in the middle of one. numpy's precision and summation order
//! throughout (measured: a mean over two axes is one pairwise sum, reduceat a segment's first value plus the pairwise sum of the rest, a
//! boolean column mask's sums left to right).

use crate::analysis::curves::env_f32;
use crate::analysis::lead::{self, Held, NOTES, PLACES, ramp32};
use crate::analysis::project::{Features, drop_scalars};
use crate::analysis::{RATE, frame_at};
use crate::np;
use crate::rng::Pcg64;

/// Arcs that reach the cage, at most.
pub const ARCS: usize = 12;
/// Bolts far behind, at most.
pub const SKY: usize = 10;
/// The vec4s of a frame (timeline); the array's size in common.glsl must agree.
pub const ROWS: usize = 4 + 2 * ARCS + SKY + NOTES;

/// [ticks, NOTES, 4]: the notes sounding now, each with a spark of its own: its place from the song's lowest notes to its highest
/// (0..1), how far its spark reaches (0..1), its age in seconds, its number (+ where it is panned, 0..1). A note begins where something
/// can be heard to begin (starts), at a peak that stands out of the octave round it and has just risen. It keeps its place while it
/// sounds, follows a voice that glides, leaps again when it is struck again, and lets go when it dies away.
fn notes(held: &[Held], volume: &[f32]) -> Vec<[[f32; 4]; NOTES]> {
    let n = held.len();
    let mut out = vec![[[0f32; 4]; NOTES]; n];
    for i in 0..n {
        for s in 0..NOTES {
            let Some(t) = held[i][s] else { continue };
            let age = (i as f64 - t[2]) / RATE as f64;
            let reach = t[1].powf(1.5) * (0.22 + 0.26 * (-age / 0.35).exp()) + 0.86 * t[6] * (-age / 0.085).exp();
            // reach is a numpy float64 (np.exp of a Python float), so its product with the float32 volume runs in double
            let v = 0.34f32 + 0.86f32 * volume[i];
            out[i][s] = [t[0] as f32, (reach * f64::from(v)) as f32, age as f32, (t[4] + 0.5 + 0.45 * t[7]) as f32];
        }
    }
    // its place: mostly how many of the song's notes are lower
    let sounding: Vec<(usize, usize)> = (0..n).flat_map(|i| (0..NOTES).map(move |s| (i, s))).filter(|&(i, s)| out[i][s][1] > 0.0).collect();
    if !sounding.is_empty() {
        let x: Vec<f32> = sounding.iter().map(|&(i, s)| out[i][s][0]).collect();
        let qs = np::linspace(0.0, 100.0, 33);
        let xp: Vec<f64> = np::percentile_list_f32(&x, &qs).iter().enumerate().map(|(k, p)| p + k as f64 * 1e-4).collect();
        let fp = np::linspace(0.0, 1.0, 33);
        let xs: Vec<f64> = x.iter().map(|&v| f64::from(v)).collect();
        let lower = np::interp(&xs, &xp, &fp);
        for (k, &(i, s)) in sounding.iter().enumerate() {
            out[i][s][0] = (0.80 * lower[k] + f64::from(0.20f32 * x[k] / (PLACES - 1) as f32)) as f32;
        }
    }
    for row in &mut out {
        let top = row.iter().map(|r| r[1]).fold(f32::NEG_INFINITY, f32::max);
        let top = if 1e-6f32 > top { 1e-6f32 } else { top };
        for r in row.iter_mut() {
            let lead = r[1] / top;
            let v = r[1] * (0.66f32 + 0.62f32 * ramp32(lead, 0.70, 1.0));
            r[1] = if v < 1.0 { v } else { 1.0 };
        }
    }
    out
}

/// Python's float `%`.
fn py_mod(a: f64, b: f64) -> f64 {
    crate::analysis::beats::py_mod(a, b)
}

struct Arc_ {
    born: usize,
    path: f64,
    size: f64,
    land: f64,
    hold: usize,
    stop: usize,
    cool: usize,
    fed: f64,
    end: usize,
    cold: usize,
}

/// The arcs that reach the cage: ([ticks, ARCS, 4] path number, age, current, cooling 0..1; [ticks, ARCS, 4] where on the cage it lands,
/// its size, seconds since it let go, unused). wanted: how many the music can feed. Each arc asks for more than the one before, so they
/// come and go one by one. An arc holds through small dips, then lets go and cools where it is; a hard hit can feed it again before it is
/// cold. On a hit one arc is the strike itself, the rest are smaller the later they come; successive strikes go to opposite sides and
/// work their way round the frame.
#[allow(clippy::type_complexity)]
fn arcs(wanted: &[f32], strike: &[f32], drop: &[bool]) -> (Vec<[[f32; 4]; ARCS]>, Vec<[[f32; 4]; ARCS]>) {
    let n = wanted.len();
    let mut a = vec![[[0f32; 4]; ARCS]; n];
    let mut b = vec![[[0f32; 4]; ARCS]; n];
    let mut rng: Vec<Pcg64> = (0..ARCS).map(|k| Pcg64::new(734 + k as u128)).collect();
    let gate: Vec<f64> = rng.iter_mut().enumerate().map(|(k, r)| k as f64 + r.uniform(0.32, 0.83)).collect();
    let mut live: Vec<Option<Arc_>> = (0..ARCS).map(|_| None).collect();
    let mut beats = 0i64;
    let rt = |x: f64| (RATE as f64 * x).round_ties_even() as usize;
    for i in 0..n {
        let w = f64::from(wanted[i]);
        let hit = f64::from(strike[i]);
        let hard = hit > 0.30 || drop[i];
        beats += i64::from(hard);
        let mut new = 0usize;
        for k in 0..ARCS {
            if live[k].as_ref().is_some_and(|t| i >= t.cold) {
                live[k] = None;
            }
            if live[k].is_none() {
                if w < gate[k] {
                    continue;
                }
                let r = &mut rng[k];
                let long = k < 3 && (new > 0 || !hard);
                let (hold, life) = if long { (r.uniform(0.10, 0.24), r.uniform(0.50, 1.30)) } else { (r.uniform(0.07, 0.15), r.uniform(0.20, 0.55)) };
                let (size, land) = if hard {
                    let power = hit.max(if drop[i] { 1.0 } else { 0.0 });
                    let size = (0.70 + 0.55 * power + 0.45 * f64::from(u8::from(drop[i]))) * [1.0, 0.60, 0.46, 0.38, 0.33][new.min(4)];
                    (size, 0.56 * beats as f64 + 0.381966 * new as f64 + r.uniform(-0.035, 0.035))
                } else {
                    let s = r.uniform(0.36, 0.56);
                    (s, r.uniform(0.0, 1.0))
                };
                let taken: Vec<f64> = live.iter().flatten().map(|o| o.land).collect();
                let spots: Vec<f64> = [0.0, 0.11, -0.11, 0.21, -0.21, 0.32, 0.43].iter().map(|d| land + d).collect();
                let gap: Vec<f64> = spots
                    .iter()
                    .map(|&x| taken.iter().map(|&o| (py_mod(x - o + 0.5, 1.0) - 0.5).abs()).fold(0.5, |m: f64, v| if v < m { v } else { m }))
                    .collect();
                let pick = spots.iter().zip(&gap).find(|(_, g)| **g > 0.085).map_or(spots[np::argmax(&gap)], |(x, _)| *x);
                let land = py_mod(pick, 1.0);
                let cool = rt(if long { r.uniform(0.34, 0.62) } else { r.uniform(0.24, 0.46) });
                let (hold_t, stop) = (i + rt(hold), i + rt(life));
                let end = i + rt(if long { 1.9 } else { 1.1 });
                live[k] = Some(Arc_ { born: i, path: (i * (ARCS + 1) + k + 1) as f64, size, land, hold: hold_t, stop, cool, fed: 1.0, end, cold: stop + cool });
                new += 1;
            } else {
                let t = live[k].as_mut().unwrap();
                if i < t.stop {
                    if i >= t.hold && w < gate[k] - 0.27 {
                        t.stop = i;
                        t.cold = i + t.cool;
                    }
                } else if w >= gate[k] && hard && i < t.end && ((i - t.stop) as f64) < 0.45 * t.cool as f64 {
                    t.stop = i + rt(rng[k].uniform(0.12, 0.34));
                    t.hold = i + rt(0.075);
                    t.cold = t.stop + t.cool;
                }
            }
            let t = live[k].as_mut().unwrap();
            if i < t.stop {
                t.fed += 0.5 * ((w - gate[k] + 0.65).clamp(0.0, 1.0) - t.fed);
            }
            let since = i.saturating_sub(t.stop) as f64;
            a[i][k] = [
                t.path as f32,
                ((i - t.born) as f64 / RATE as f64) as f32,
                ((0.46 + 0.54 * t.fed) * (0.55 + 0.45 * t.size.min(1.6))) as f32,
                (since / t.cool as f64) as f32,
            ];
            b[i][k] = [t.land as f32, t.size as f32, (since / RATE as f64) as f32, 0.0];
        }
    }
    for row in &mut a {
        let load = np::pairwise_sum(&row.iter().map(|x| x[2] * (1.0f32 - x[3])).collect::<Vec<f32>>());
        let load = 0.0f32 + load;
        let div = (1.0f32 + 0.42f32 * (load - 2.1f32).max(0.0)).sqrt();
        for x in row.iter_mut() {
            x[2] /= div;
        }
    }
    (a, b)
}

/// [ticks, SKY, 4]: the storm far behind: each bolt's number, age, strength, and how far it is spent (0..1). How many a hit lights, how
/// bright they are and how long they last all go with the volume it lands in: one faint bolt for a soft kick in a quiet passage, half the
/// sky for a hard one at full volume, every step between. The owner, 2026-12-16: "tune down the background bolts to be 20% less bright
/// and fire 20% less often": every fifth hit that would light the sky (a drop's never) lights nothing, and every bolt is 0.8 as strong.
fn sky(volume: &[f32], kicks: &[f32], snap: &[f32], syllable: &[f32], drop: &[bool]) -> Vec<[[f32; 4]; SKY]> {
    let n = volume.len();
    let mut out = vec![[[0f32; 4]; SKY]; n];
    let (mut until, mut strong) = ([0usize; SKY], [0f64; SKY]);
    let (mut prev, mut count) = (-(RATE as i64), 0usize);
    for i in 0..n {
        if !(kicks[i] > 0.025f32 || snap[i] > 0.30f32 || drop[i]) {
            continue;
        }
        let v = f64::from(volume[i]);
        let d = f64::from(u8::from(drop[i]));
        let drum = f64::from(kicks[i]).max(d);
        let accent = drum.max(f64::from(snap[i]) * (0.48 + 0.30 * f64::from(syllable[i])));
        if drum == 0.0 && (((i as i64 - prev) as f64) < 0.16 * RATE as f64 || accent * v < 0.14) {
            continue;
        }
        prev = i as i64;
        count += 1;
        if count % 5 == 0 && !drop[i] {
            continue;
        }
        let bolts = if drum > 0.0 { 1 + (4.8 * v.powf(1.5) * drum + 0.25) as usize + 2 * usize::from(drop[i]) } else { 1 + (1.5 * v * accent) as usize };
        let power = 0.8 * (0.20 + 0.80 * v.powf(1.2)) * (0.35 + 0.65 * accent);
        for j in 0..bolts {
            let weight = power / (1.0 + 0.36 * j as f64);
            let left: Vec<f64> = (0..SKY).map(|s| if until[s] > i { strong[s] * (until[s] - i) as f64 } else { 0.0 }).collect();
            let s = np::argmin(&left);
            if until[s] > i && !drop[i] && weight * RATE as f64 * 0.3 < left[s] {
                break;
            }
            let life = ((0.22 + 0.42 * v - 0.025 * j as f64) * RATE as f64).round_ties_even().max(2.0) as usize;
            let end = n.min(i + life);
            for row in out.iter_mut().take(end.max(until[s])).skip(i) {
                row[s] = [0.0; 4];
            }
            until[s] = end;
            strong[s] = weight;
            for (k, row) in out.iter_mut().enumerate().take(end).skip(i) {
                let age = (k - i) as f64;
                row[s] = [(i * (SKY + 1) + j + 1) as f32, (age / RATE as f64) as f32, weight as f32, (age / life as f64) as f32];
            }
        }
    }
    out
}

/// The newest of these events: its number, how long ago, how hard, the volume then.
fn last(events: &[f32], volume: &[f32]) -> Vec<[f32; 4]> {
    let mut l = 0usize;
    events
        .iter()
        .enumerate()
        .map(|(at, &e)| {
            if e > 0.0 && at > l {
                l = at;
            }
            [l as f32, ((at - l) as f64 / RATE as f64) as f32, events[l], volume[l]]
        })
        .collect()
}

/// [frames, ROWS, 4] float32: u_discharge for every frame. weights: the kick on each frame, 0..1 (badge::motion). The rows:
///
/// - 0: volume, voice, syllable
/// - 1: thump, snap, pull
/// - 2: the last kick: its number, age, weight, the volume then
/// - 3: the last snare or stab, the same
/// - from 4: the arcs, then the arcs again (arcs()), the sky (sky()), the notes (notes())
pub fn timeline(f: &Features, weights: &[f32]) -> Vec<[[f32; 4]; ROWS]> {
    let frames: Vec<usize> = (0..f.n).map(|i| frame_at(i as i64, f.fps, RATE) as usize).collect();
    let n = frames[frames.len() - 1] + 1;
    let h = &f.heard;
    let curve = |x: &[f32]| -> Vec<f32> { (0..n).map(|i| x[i.min(x.len() - 1)]).collect() };
    let ticks = |x: &[f32]| -> Vec<f32> {
        let mut out = vec![0f32; n];
        for (k, &v) in x.iter().enumerate().take(frames.len()) {
            if v > out[frames[k]] {
                out[frames[k]] = v;
            }
        }
        out
    };
    let events: Vec<(usize, usize, bool)> =
        f.events.iter().map(|&(a, b, main)| (frames[a.min(f.n - 1)], frames[b.min(f.n - 1)] + usize::from(b >= f.n), main)).collect();
    let (energy, bass) = (curve(&h.s.energy), curve(&h.s.bass));
    let (_, build, _) = drop_scalars(&events, RATE, n);
    let lead::Sound { volume: quick, voice, syllable, starts, pan, .. } = lead::sound(&h.pcm, n);
    let loud = curve(&h.s.loud);
    let volume: Vec<f32> = (0..n).map(|i| 0.50f32 * quick[i] + 0.29f32 * ramp32(loud[i], 0.33, 1.39) + 0.21f32 * energy[i]).collect();
    let mut drop = vec![false; n];
    let mut section = vec![0f32; n];
    for &(a, b, main) in &events {
        drop[a] = true;
        for v in &mut section[a..b.min(n)] {
            *v = if main { 1.0 } else { 0.70 };
        }
    }
    let kicks = ticks(&weights.iter().map(|w| w.clamp(0.0, 1.0)).collect::<Vec<f32>>());
    let mut snap = vec![0f32; f.n];
    for r in &f.hits {
        let v = ramp32(r[1], 0.45, 1.35) * (0.42f32 + 0.58f32 * r[2]);
        let k = r[0] as usize;
        if v > snap[k] {
            snap[k] = v;
        }
    }
    let snap: Vec<f32> = ticks(&snap).iter().zip(&kicks).map(|(s, k)| s * (1.0f32 - k)).collect();
    let (thump, crack) = (env_f32(&kicks, 0.0, 0.088, RATE), env_f32(&snap, 0.0, 0.061, RATE));
    let lead = (RATE as f64 * 0.085).round_ties_even() as usize;
    let mut pull = vec![0f32; n];
    for i in 0..n {
        if !(kicks[i] > 0.42f32 || drop[i]) {
            continue;
        }
        let start = i.saturating_sub(lead);
        let top = f64::from(kicks[i]).max(f64::from(u8::from(drop[i])));
        for (m, slot) in pull[start..i].iter_mut().enumerate() {
            let x = (m + 1) as f64 / lead as f64;
            let v = top * (x * x);
            if v > f64::from(*slot) {
                *slot = v as f32;
            }
        }
    }
    for (p, t) in pull.iter_mut().zip(&thump) {
        *p *= 1.0f32 - t;
    }
    let field: Vec<f32> = (0..n).map(|i| 0.55f32 * energy[i] + 0.27f32 * volume[i] + 0.18f32 * bass[i]).collect();
    let drop_env = env_f32(&drop.iter().map(|&d| f32::from(u8::from(d))).collect::<Vec<f32>>(), 0.0, 0.092, RATE);
    let wanted: Vec<f32> = (0..n)
        .map(|i| {
            let steady = (6.8f32 * (field[i] - 0.50f32)).max(0.0) + section[i] * (0.38f32 + 0.82f32 * volume[i]);
            let thrust = thump[i] * (1.9f32 + 3.6f32 * volume[i]) + 1.27f32 * crack[i] + 0.82f32 * syllable[i];
            let w = (steady + thrust * ramp32(field[i] + 0.16f32 * section[i], 0.29, 0.88)) * (1.0f32 - 0.65f32 * build[i].powf(3.0));
            let floor = drop_env[i] * (6.8f32 + 4.7f32 * field[i]);
            if w >= floor || w.is_nan() { w } else { floor }
        })
        .collect();
    let (arc_a, arc_b) = arcs(&wanted, &kicks, &drop);
    let skies = sky(&volume, &kicks, &snap, &syllable, &drop);
    let nts = notes(&lead::held(&h.pcm, n, &pan, &starts), &volume);
    let lk = last(&kicks.iter().map(|&k| if k > 0.025f32 { k } else { 0.0 }).collect::<Vec<f32>>(), &volume);
    let ls = last(&snap.iter().map(|&s| if s > 0.28f32 { s } else { 0.0 }).collect::<Vec<f32>>(), &volume);
    frames
        .iter()
        .map(|&t| {
            let mut row = [[0f32; 4]; ROWS];
            row[0] = [volume[t], voice[t], syllable[t], 0.0];
            row[1] = [thump[t], crack[t], pull[t], 0.0];
            row[2] = lk[t];
            row[3] = ls[t];
            row[4..4 + ARCS].copy_from_slice(&arc_a[t]);
            row[4 + ARCS..4 + 2 * ARCS].copy_from_slice(&arc_b[t]);
            row[4 + 2 * ARCS..4 + 2 * ARCS + SKY].copy_from_slice(&skies[t]);
            row[4 + 2 * ARCS + SKY..].copy_from_slice(&nts[t]);
            row
        })
        .collect()
}
