//! The flight through a planet's rings (`shaders/scenes/first_light.glsl`), worked out once a song: where the eye is, where the sun
//! stands behind the planet, and the ice that comes by. By jaserand-1985, from their fork of WaveForm; the camera's shots are ours.
//!
//! It is one flight without a cut. The song's quiet parts are low among the ice, or under the rings, in the planet's shadow. Each drop
//! is a sunrise: the sun's edge comes out from behind the planet on its first beat, and the eye rises out of the ice with it. In the
//! last one it goes highest, until all of the planet and its rings are in the picture.
//!
//! In the fork each part had the planet in the middle, as large every time. Here every part is dealt a shot (`ICE`, `DAY`, `UNDER`): how
//! high, how far off, to which side of the picture the planet stands, how long the lens, how the horizon leans. No shot comes twice before all of its kind have been
//! seen, and then from the other side. The eye glides from one to the next all the time, slowly.
//!
//! Lengths are in planet radii. The planet's middle is at 0, x goes from the eye to it, y to the right, z up from the rings' plane.

use std::f64::consts::{FRAC_PI_2, TAU};

use rayon::prelude::*;

use crate::analysis::RATE;
use crate::analysis::project::Features;
use crate::models::{Chance, Copy, Eye, cross, dot, turned, unit};

/// What a look can have a field of (its `"field"`): the ice of these rings, drawn from `models::ice`.
pub const FIELDS: [&str; 1] = ["ice"];
/// Nothing is drawn that is nearer than this.
pub const NEAR: f64 = 3e-5;

/// Where the moon goes that shows how far the song is: the radius of the rings' gap, how large the moon is, and how far to either side
/// of the middle it is at the song's ends in a picture of 16:9, in degrees round the planet. The shader has the same.
pub const GAP: f64 = 1.6;
pub const MOON: f64 = 0.0185;
pub const MOON_SPAN: f64 = 20.5;

/// Half the sun's width, in degrees, and how far behind the planet's edge it waits for its drop: hidden by a hair.
const SUN: f64 = 0.42;
const WAITS: f64 = -0.92 * SUN;
/// The eye's distance from the planet, low in the ice: in a thin place of the rings.
const PLACE: f64 = 2.318;
/// One way to look at it all.
#[derive(Clone, Copy, Debug)]
struct Shot {
    /// How high over the rings the eye is, below 0 under them, and how much farther off than `PLACE`.
    high: f64,
    back: f64,
    /// Degrees that it looks to the right of the planet's middle, and over it (under it from below).
    pan: f64,
    tilt: f64,
    /// How long the lens is: 1 sees 75 degrees across.
    lens: f64,
    /// Degrees that the horizon leans.
    roll: f64,
}

const fn shot(high: f64, back: f64, pan: f64, tilt: f64, lens: f64, roll: f64) -> Shot {
    Shot { high, back, pan, tilt, lens, roll }
}

/// Low in the ice.
const ICE: [Shot; 6] = [
    shot(0.0062, 0., 1., 12., 1., 2.),
    shot(0.0090, 0., -11., 10., 1.16, -6.),
    shot(0.0058, 0., 12., 13.5, 0.84, 5.),
    shot(0.0150, 0., -7., 11., 1.20, 4.),
    shot(0.0075, 0., 9., 11., 0.92, -8.),
    shot(0.0220, 0., -13., 11., 0.88, 7.),
];
/// In the light, on a drop.
const DAY: [Shot; 6] = [
    shot(0.13, 0.05, 7., 8., 1., -4.),
    shot(0.42, 0.60, -9., 5.5, 1.10, 6.),
    shot(0.24, 0., -13., 8., 0.86, -7.),
    shot(0.68, 1.30, 7., 3.5, 1.16, -5.),
    shot(0.075, 0., 10., 12., 1.08, 6.),
    shot(0.55, 0.95, 11., 5., 0.95, 8.),
];
/// From below them.
const UNDER: [Shot; 4] =
    [shot(-0.05, 0., 3., 12., 1., 3.), shot(-0.13, 0.05, -10., 10., 1.05, -7.), shot(-0.30, 0.45, 8., 6.5, 1.12, 6.), shot(-0.08, 0., 11., 10., 0.88, -5.)];
/// The last drop: all of it.
const WHOLE: Shot = shot(0.98, 1.95, 0., 2., 1.12, 3.);
/// ... and from there slowly on, nearer again and round to one side, for as long as it lasts.
const ON: Shot = shot(0.34, 0.35, 14., 7., 1.28, -9.);
/// A drop without a ring goes this high at most, and a song without drops.
const SOFTLY: f64 = 0.06;
/// Seconds a shot lasts, about, and the most that the way to it takes.
const LASTS: f64 = 19.;
const GLIDE: f64 = 17.;

/// How far it flies in a second of the musical clock.
const SPEED: f64 = 0.0022;
/// Drops closer than this are one.
const CLOSE: f64 = 6.;
/// It goes under the rings between two drops only when there is so much time.
const TIME_TO_DIVE: f64 = 21.;
/// Ice that is so far behind the eye comes again from the front.
const BEHIND: f64 = 0.002;
/// The ice lies this deep, but for a few pieces at the sides, so that none stands before the moon for long.
const DEEP: f64 = 0.0027;
/// Where a piece is that is not to be seen: far aside.
const AWAY: f64 = 90.;
/// Loose ice that the eye would climb or sink past quicker than this (radians a second) is not there at all: it would be a smear.
const PAST: f64 = 0.3;

fn ease(x: f64) -> f64 {
    let x = x.clamp(0., 1.);
    x * x * x * (x * (x * 6. - 15.) + 10.)
}

/// Where `ease` is `y`.
fn eased(y: f64) -> f64 {
    let (mut low, mut high) = (0., 1.);
    for _ in 0..40 {
        let half = 0.5 * (low + high);
        if ease(half) < y { low = half } else { high = half }
    }
    low
}

/// A value that goes from one place to the next, each time as smoothly as it can.
struct Way {
    first: f64,
    /// From when, until when, and by how much.
    steps: Vec<(f64, f64, f64)>,
}

impl Way {
    fn from(first: f64) -> Self {
        Self { first, steps: vec![] }
    }

    fn to(&mut self, from: f64, until: f64, place: f64) {
        let by = place - self.end();
        self.steps.push((from, until.max(from + 0.5), by));
    }

    /// Where it is when all of it is done.
    fn end(&self) -> f64 {
        self.first + self.steps.iter().map(|s| s.2).sum::<f64>()
    }

    fn at(&self, t: f64) -> f64 {
        self.first + self.steps.iter().map(|&(from, until, by)| by * ease((t - from) / (until - from))).sum::<f64>()
    }
}

/// One sunrise.
#[derive(Clone, Copy, Debug)]
struct Rise {
    at: f64,
    /// When the sun has begun to go again, and how long that takes. None: it stays till the song ends.
    sets: Option<(f64, f64)>,
    /// How far the sun comes out at once, in degrees, and how long that takes: a moment, or longer in a song without drops.
    out: f64,
    pace: f64,
    /// How great it is, 0 to 1.
    size: f64,
}

/// What there is to know of a song, each curve at the analysis' rate.
pub struct Heard<'a> {
    pub long: f64,
    /// The start and end of each drop in seconds, and whether it is a big one.
    pub drops: &'a [(f64, f64, bool)],
    /// Where a song without drops gets going and calms down.
    pub body: (f64, f64),
    /// The musical clock.
    pub flow: &'a [f32],
}

/// The flight at one moment.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: Eye,
    /// The way to the sun, and how much of it is out, 0 to 1.
    pub sun: [f64; 3],
    pub out: f64,
    /// How far its middle is past the planet's edge, in degrees; below 0 behind it.
    pub past: f64,
    /// The way to the light that the planet keeps from the rings. After a drop it goes on up, and the light comes over them.
    pub shade: [f64; 3],
    pub flood: f64,
    /// Seconds since the last sunrise, and how great it was, 0 to 1.
    pub since: f64,
    pub size: f64,
    /// How far the ice has gone by.
    pub flown: f64,
}

/// One piece of ice, or many: it comes by again and again, each time somewhere else.
struct Piece {
    shape: usize,
    size: f64,
    /// It is by itself, not in the rings.
    #[cfg(test)]
    loose: bool,
    /// Where it is on the way, and after how much of it it comes again.
    along: f64,
    long: f64,
    /// Which of the places are its own.
    first: usize,
    turn: [f64; 4],
    axis: [f64; 3],
    spin: f64,
}

/// Shots of one kind, dealt one after the other: all of them before one comes again, and then from its other side. No two in a row look to the
/// same side of the planet.
struct Deck {
    order: Vec<Shot>,
    next: usize,
}

impl Deck {
    fn new(shots: &[Shot], chance: &mut Chance) -> Self {
        let mut order = shots.to_vec();
        for k in (1..order.len()).rev() {
            order.swap(k, chance.between(0., k as f64 + 1.) as usize);
        }
        Self { order, next: 0 }
    }

    fn deal(&mut self, last: &mut f64) -> Shot {
        let (n, k) = (self.order.len(), self.next);
        self.next += 1;
        let mut s = self.order[k % n];
        // After the first time round it has another height as well: the mean of its own and the next one's.
        if k >= n {
            let other = self.order[(k + 1) % n];
            (s.high, s.back, s.lens) = (0.5 * (s.high + other.high), 0.5 * (s.back + other.back), 0.5 * (s.lens + other.lens));
        }
        if s.pan * *last > 0. {
            (s.pan, s.roll) = (-s.pan, -s.roll);
        }
        *last = s.pan;
        s
    }
}

/// Where the eye is and how it looks, each on a way of its own.
struct Gaze {
    height: Way,
    back: Way,
    /// Times `Shot::tilt`: 1 while the eye looks up at the planet from over the rings, -1 from under them.
    side: Way,
    pan: Way,
    tilt: Way,
    lens: Way,
    roll: Way,
}

impl Gaze {
    fn from(s: Shot) -> Self {
        let [height, back, side, pan, tilt, lens, roll] = [s.high, s.back, 1., s.pan, s.tilt, s.lens, s.roll].map(Way::from);
        Self { height, back, side, pan, tilt, lens, roll }
    }

    /// Glide to a shot, from one moment to another. How it looks takes a little longer than where it is, so that it never stands still.
    fn to(&mut self, from: f64, until: f64, s: Shot) {
        self.height.to(from, until, s.high);
        self.back.to(from, until, s.back);
        self.look(from, until, s);
    }

    fn look(&mut self, from: f64, until: f64, s: Shot) {
        let later = until + 0.25 * (until - from);
        self.pan.to(from, later, s.pan);
        self.tilt.to(from, until, s.tilt);
        self.lens.to(from, later, s.lens);
        self.roll.to(from, later, s.roll);
    }
}

pub struct Flight {
    long: f64,
    rises: Vec<Rise>,
    gaze: Gaze,
    /// Where on the planet's edge the sun is nearest to coming out, in degrees, 90 at the top; and how far past the edge, below 0 behind it.
    sun_at: Way,
    sun_past: Way,
    flood: Way,
    flown: Vec<f64>,
    pieces: Vec<Piece>,
    /// To the side and up, each time that a piece comes by.
    places: Vec<[f32; 2]>,
}

impl Flight {
    /// A song's, for one variation of the look (`seed`, 0 to 1).
    pub fn of(f: &Features, seed: f64) -> Self {
        let second = |i: usize| i as f64 / f.fps as f64;
        let drops: Vec<(f64, f64, bool)> = f.events.iter().map(|&(a, b, main)| (second(a), second(b), main)).collect();
        // Where a song without drops gets going: where the six seconds after a moment are fuller than those before it by the most.
        let (energy, wide) = (f.get("energy"), 6 * f.fps);
        let mean = |a: usize, b: usize| energy[a.min(f.n - 1)..b.min(f.n)].iter().sum::<f32>() / wide as f32;
        let step = |i: usize| mean(i, i + wide) - mean(i.saturating_sub(wide), i);
        let gets_going = (f.n / 4..(3 * f.n / 5).max(f.n / 4 + 1)).step_by(f.fps).max_by(|&a, &b| step(a).total_cmp(&step(b))).unwrap_or(0);
        Self::new(&Heard { long: f.duration, drops: &drops, body: (second(gets_going), 0.85 * f.duration), flow: f.heard.s.get("flow") }, seed)
    }

    pub fn new(song: &Heard, seed: f64) -> Self {
        let long = song.long.max(1.);
        let mut drops: Vec<(f64, f64, bool)> = vec![];
        for &(a, b, main) in song.drops {
            match drops.last_mut() {
                Some(last) if a < last.1 + CLOSE => (last.1, last.2) = (last.1.max(b), last.2 || main),
                _ => drops.push((a, b, main)),
            }
        }
        let calm = drops.is_empty();
        if calm {
            let (a, b) = song.body;
            drops.push((a.clamp(0.25 * long, 0.6 * long), b.clamp(0.75 * long, long), false));
        }
        let last = drops.iter().rposition(|d| d.2).filter(|&k| k > 0 || drops[k].1 - drops[k].0 > 14.);
        let mut chance = Chance::new((seed * 1e6) as u64 + 11);
        let (mut ice, mut day, mut below) = (Deck::new(&ICE, &mut chance), Deck::new(&DAY, &mut chance), Deck::new(&UNDER, &mut chance));
        let mut pan = 0.;

        // It begins over the ice and goes down into it, while the dawn grows.
        let begin = drops[0].0;
        let first = ice.deal(&mut pan);
        let mut gaze = Gaze::from(Shot {
            high: first.high + 0.035,
            tilt: first.tilt - 1.5,
            pan: 0.4 * first.pan,
            roll: -0.5 * first.roll,
            lens: 0.94 * first.lens,
            ..first
        });
        // The shots of a stretch, one after the other, the first one on its way already.
        fn stretch(gaze: &mut Gaze, deck: &mut Deck, pan: &mut f64, from: f64, until: f64, most: f64) {
            let n = ((until - from) / LASTS).round().max(1.) as usize;
            let each = (until - from) / n as f64;
            for k in 1..n {
                let (at, mut s) = (from + k as f64 * each, deck.deal(pan));
                s.high = s.high.min(most);
                gaze.to(at - 2., at - 2. + (0.95 * each).min(GLIDE), s);
            }
        }
        gaze.to(0., (0.7 * begin).clamp(4., GLIDE), first);
        stretch(&mut gaze, &mut ice, &mut pan, 0., begin, 1.);
        let (mut sun_at, mut sun_past, mut flood) = (Way::from(chance.between(58., 122.)), Way::from(-5.), Way::from(0.));
        sun_past.to(0., 0.7 * begin, -2.6);
        let (mut rises, mut under) = (vec![], false);
        for (k, &(at, end, main)) in drops.iter().enumerate() {
            let (great, before) = (last == Some(k), if k == 0 { at } else { at - drops[k - 1].1 });
            let next = drops.get(k + 1).map(|d| d.0);
            let mut s = if great { WHOLE } else { day.deal(&mut pan) };
            if great {
                s.roll *= if chance.between(0., 1.) < 0.5 { 1. } else { -1. };
            } else if !main {
                s.high = s.high.min(SOFTLY);
                s.back = 0.;
            }
            // How long the way up takes: the longer the higher it goes, and it may go on after a short drop.
            let climbs = (7. + 12. * s.high).clamp(7., GLIDE).max((0.7 * (end - at)).min(GLIDE));
            sun_past.to(at - (0.6 * before).clamp(0.5, 9.), at, WAITS);
            if calm {
                gaze.to(at - 6., at + 20., s);
                sun_past.to(at, at + 24., 1.6);
                flood.to(at, at + 16., 1.);
            } else {
                if under {
                    // Up through the rings just before the first beat, so that the way is free when the sun comes out.
                    let low = gaze.height.end();
                    let from = at - 0.6 - climbs * eased(-low / (s.high - low));
                    gaze.to(from, from + climbs, s);
                    gaze.side.to(at - 6.5, at + 4., 1.);
                } else {
                    gaze.to(at - 1.2, at - 1.2 + climbs, s);
                }
                let climb = if great {
                    24.
                } else if main {
                    2.4
                } else {
                    0.1
                };
                sun_past.to(at + if great { 1.5 } else { 0. }, if great { end.max(at + 12.) } else { at + 5.5 }, WAITS + climb);
                flood.to(at - 0.05, at + 1.9, if main { 1. } else { 0.4 });
            }
            if great {
                let side = if pan > 0. { -1. } else { 1. };
                pan = side * ON.pan;
                gaze.to(at + climbs - 4., (end + 5.).max(at + climbs + 8.), Shot { pan, roll: side * ON.roll, ..ON });
            } else {
                stretch(&mut gaze, &mut day, &mut pan, at, end, if main || calm { 1. } else { SOFTLY });
            }
            under = false;
            let gap = next.unwrap_or(long) - end;
            let sets = (gap > 5.).then(|| (end + 0.3, (0.42 * gap).clamp(3.5, 10.)));
            let (out, pace, size) = if calm {
                (0.6, 0.35, 0.5)
            } else if main {
                (1.05, 6.5, 1.)
            } else {
                (0.42, 5., 0.45)
            };
            rises.push(Rise { at, sets, out, pace, size });
            let Some((from, takes)) = sets else { continue };
            flood.to(from, from + takes, 0.);
            match next {
                Some(next) => {
                    // The sun goes on behind the planet to where it will rise next, and by the other edge if the eye is under the rings by then.
                    let place = [118., 62., 98., 50., 130., 80.][(k + (seed * 6.) as usize) % 6];
                    under = gap > TIME_TO_DIVE && k % 2 == 0;
                    if under {
                        let s = below.deal(&mut pan);
                        let (down, up) = (from + (0.45 * gap).min(GLIDE), next - (0.35 * gap).min(10.));
                        gaze.to(from, down, s);
                        gaze.side.to(from + 0.1 * (down - from), down, -1.);
                        stretch(&mut gaze, &mut below, &mut pan, down, up, 0.);
                        sun_past.to(from, from + 0.8 * (down - from), -7.);
                        sun_at.to(from + 1., down + 1., -78.);
                        sun_past.to(down - 2., 0.5 * (down + up) + 1., -1.7);
                        sun_past.to(0.5 * (down + up) + 1., up + 1., -8.);
                        sun_at.to(up - 2., next - 2.5, place);
                    } else {
                        let s = ice.deal(&mut pan);
                        let down = from + (0.75 * gap).min(GLIDE);
                        gaze.to(from, down, s);
                        stretch(&mut gaze, &mut ice, &mut pan, from, next, 1.);
                        sun_past.to(from, from + takes, -3.2);
                        sun_at.to(from + takes, next - 2., place);
                    }
                }
                None => {
                    sun_past.to(from, long - (0.12 * gap).min(3.), -1.9);
                    // The end: away from it, slowly, and still on the way as the picture fades.
                    let s = day.deal(&mut pan);
                    gaze.to(from, long + 4., Shot { high: 0.16, back: 1.5, pan: 0.5 * s.pan, tilt: 5., lens: 1., roll: 0.5 * s.roll });
                }
            }
        }
        let mut flown: Vec<f64> = song.flow.iter().map(|&f| SPEED * f64::from(f)).collect();
        if flown.len() < 2 {
            flown = (0..=(long * RATE as f64) as usize).map(|i| SPEED * i as f64 / RATE as f64).collect();
        }
        let mut flight = Self { long, rises, gaze, sun_at, sun_past, flood, flown, pieces: vec![], places: vec![] };
        flight.freeze();
        flight
    }

    fn flown(&self, t: f64) -> f64 {
        let (x, last) = (t * RATE as f64, self.flown.len() - 1);
        let lo = (x.max(0.) as usize).min(last - 1);
        self.flown[lo] + (self.flown[lo + 1] - self.flown[lo]) * (x - lo as f64)
    }

    /// When so much of the way has gone by.
    fn passed(&self, way: f64) -> f64 {
        (self.flown.partition_point(|&f| f < way) as f64 / RATE as f64).min(self.long)
    }

    /// How far to the right the eye is.
    fn aside(t: f64) -> f64 {
        0.02 * (0.043 * t + 0.6).sin() + 0.007 * (0.101 * t).sin()
    }

    /// The flight at `t` seconds, in a picture so much wider than high.
    pub fn at(&self, t: f64, aspect: f64) -> View {
        let g = &self.gaze;
        let height = g.height.at(t);
        let at = [-PLACE - g.back.at(t), Self::aside(t), height];
        // 75 degrees across in 16:9. In a narrow picture the planet still fits.
        let focal = 2.321 * g.lens.at(t) * (0.8 * aspect).clamp(0.5, 1.);
        // Never so far aside that the moon goes out of the picture: there it holds back, softly.
        let moon = moon(t / self.long, aspect);
        let to = [0, 1].map(|k| moon[k] - at[k]);
        let held = |off: f64, most: f64| {
            let free = 0.6 * most;
            if off.abs() > free { off.signum() * (free + (most - free) * ((off.abs() - free) / (most - free)).tanh()) } else { off }
        };
        let (aside, above) = (to[1].atan2(to[0]), (-height).atan2(to[0].hypot(to[1])));
        let yaw = (-at[1]).atan2(-at[0]) + (g.pan.at(t) + 1.3 * (0.067 * t + 1.1).sin()).to_radians();
        let yaw = aside + held(yaw - aside, 0.84 * (aspect / focal).atan());
        let pitch = (g.side.at(t) * g.tilt.at(t)).to_radians() - height.atan2(-at[0]);
        let pitch = above + held(pitch - above, 0.71 * (1. / focal).atan());
        let roll = (g.roll.at(t) + 1.2 * (0.055 * t + 1.9).sin()).to_radians();
        let ahead = [pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), pitch.sin()];
        let flat = unit(cross([0., 0., 1.], ahead));
        let over = cross(ahead, flat);
        let mix = |a: [f64; 3], b: [f64; 3], (s, c): (f64, f64)| std::array::from_fn(|k| c * a[k] + s * b[k]);
        let right = mix(flat, over, (-roll).sin_cos());

        let to = unit(at.map(|c| -c));
        let up = unit(std::array::from_fn(|k| f64::from(u8::from(k == 2)) - to[k] * to[2]));
        let beside = cross(up, to);
        let edge = (1. / dot(at, at).sqrt()).asin();
        let place = self.sun_at.at(t).to_radians();
        let rim = mix(beside, up, place.sin_cos());
        let past = |degrees: f64| mix(to, rim, (edge + degrees.to_radians()).min(FRAC_PI_2 * 1.4).sin_cos());
        let mut degrees = self.sun_past.at(t);
        let (mut since, mut size) = (99., 0.);
        for rise in self.rises.iter().filter(|r| t >= r.at) {
            let gone = rise.sets.map_or(0., |(from, takes)| ease((t - from) / takes));
            degrees += rise.out * (1. - (-rise.pace * (t - rise.at)).exp()) * (1. - gone);
            (since, size) = (t - rise.at, rise.size);
        }
        let flood = self.flood.at(t);
        let eye = Eye { at, right, up: cross(ahead, right), ahead, focal };
        View {
            eye,
            sun: past(degrees),
            out: ease(0.5 + 0.5 * degrees / SUN),
            past: degrees,
            shade: past(degrees + 40. * flood),
            flood,
            since,
            size,
            flown: self.flown(t),
        }
    }

    /// Lay the ice out along the whole way, clear of the eye.
    fn freeze(&mut self) {
        /// How a kind of ice lies.
        #[derive(Clone, Copy, PartialEq)]
        enum Lies {
            /// Round the eye.
            Near,
            /// In the rings.
            In,
            /// Large ones by themselves: beside the way, lower than the eye when it is high.
            Apart,
        }
        let kinds = [(5000, 0.016, Lies::Near), (2600, 0.034, Lies::In), (5200, 0.12, Lies::In), (420, 0.16, Lies::In), (13, 0.115, Lies::Apart)];
        let whole = *self.flown.last().expect("at least two");
        let through: Vec<f64> = (1..(self.long * 20.) as usize)
            .map(|i| i as f64 / 20.)
            .filter(|&t| (self.gaze.height.at(t) > 0.) != (self.gaze.height.at(t - 0.05) > 0.))
            .collect();
        // The eye's height, and how fast it climbs, four times a second.
        let heights: Vec<f64> = (0..=(self.long * 4.) as usize + 1).map(|i| self.gaze.height.at(i as f64 / 4.)).collect();
        let swept = |way: f64, z: f64, long: f64| {
            let (from, until) = ((self.passed(way - long) * 4.) as usize, (self.passed(way + BEHIND) * 4.) as usize + 1);
            (from.max(1)..until.min(heights.len() - 1)).any(|i| {
                let (ahead, climbs) = (way - self.flown(i as f64 / 4.), 2. * (heights[i + 1] - heights[i - 1]).abs());
                climbs > PAST * ahead.hypot(z - heights[i])
            })
        };
        let laid: Vec<(Piece, Vec<[f32; 2]>)> = kinds
            .iter()
            .enumerate()
            .flat_map(|(kind, &(count, long, lies))| (0..count).map(move |k| (kind, k, long, lies)))
            .collect::<Vec<_>>()
            .into_par_iter()
            .map(|(kind, k, long, lies)| {
                let mut chance = Chance::new((1 + kind as u64) * 1_000_003 + k as u64);
                let size = match lies {
                    Lies::Near => 1e-4 * (0.55 * chance.around() - 3.1).exp(),
                    Lies::In if long > 0.15 => chance.between(7e-4, 2.6e-3),
                    Lies::In => (4.5e-5 * (0.95 * chance.around() + 0.75).exp()).min(1.5e-3),
                    Lies::Apart => chance.between(1.2e-3, 5.2e-3),
                };
                let along = chance.between(0., long);
                let stands = chance.between(0., 1.) < 0.12;
                let need = 1.35 * size + if lies == Lies::Near { 1.2e-4 } else { 4.2e-4 };
                let laps = ((whole + BEHIND - along) / long).ceil().max(0.) as usize + 2;
                let places = (0..laps)
                    .map(|lap| {
                        let way = along + lap as f64 * long;
                        let then = self.passed(way);
                        let (y, h) = (Self::aside(then), self.gaze.height.at(then));
                        let whose = if chance.between(0., 1.) < 0.5 { -1. } else { 1. };
                        // What stands high passes on the side where the moon is not.
                        let free = if then < 0.5 * self.long { 1. } else { -1. };
                        let (mut aside, z) = match lies {
                            Lies::Near => {
                                let round = h.abs() < 0.02 || k % 4 == 0;
                                (0.0042 * chance.around(), if round { h + 1.5e-3 * chance.around() } else { 2e-3 * chance.around() })
                            }
                            Lies::In => {
                                let wide = if long < 0.1 { 0.014 } else { 0.05 };
                                let mut z = (0.0011 + 0.0012 * (long / 0.12).min(1.)) * chance.around() - 2.5e-4;
                                let aside = wide * chance.around();
                                if stands && size > 7e-4 && aside * free > 0.012 {
                                    z += 0.0022 * h.signum();
                                } else if size > 2.6e-4 {
                                    let top = if aside * free > 0. { 1.6 * DEEP } else { DEEP } - size;
                                    z = (z * 1.3).clamp(-top.max(0.), top.max(0.));
                                }
                                (aside, z)
                            }
                            Lies::Apart => {
                                let off = free * chance.between(0.013, 0.05);
                                let lower = chance.between(0.006, 0.027) * (h.abs() / 0.1).min(1.);
                                (off, h - if h < 0. { -lower } else { lower } - h.signum() * (0.02 - h.abs()).max(0.) * 0.2)
                            }
                        };
                        let clear = |aside: f64, beside: f64, off: [f64; 2]| {
                            let left = need * need - off[0] * off[0] - off[1] * off[1];
                            if left > 0. && (aside - beside).powi(2) < left { beside + whose * left.sqrt() } else { aside }
                        };
                        aside += y;
                        aside = clear(aside, y, [z - h, 0.]);
                        for &t in &through {
                            aside = clear(aside, Self::aside(t), [z, way - self.flown(t)]);
                        }
                        if lies != Lies::In && swept(way, z, long) {
                            aside = AWAY;
                        }
                        [aside as f32, z as f32]
                    })
                    .collect();
                let (turn, axis) = (chance.turn(), chance.way());
                (
                    Piece {
                        shape: k % 5,
                        size,
                        #[cfg(test)]
                        loose: lies != Lies::In,
                        along,
                        long,
                        first: 0,
                        turn,
                        axis,
                        spin: 0.16 * chance.around(),
                    },
                    places,
                )
            })
            .collect();
        for (mut piece, places) in laid {
            piece.first = self.places.len();
            self.places.extend(places);
            self.pieces.push(piece);
        }
    }

    /// Every piece of ice there is at `t`, told from the eye, with its shape.
    pub fn ice(&self, view: &View, t: f64) -> impl Iterator<Item = (usize, Copy)> {
        self.pieces.iter().map(move |p| {
            let lap = ((view.flown - BEHIND - p.along) / p.long).ceil().max(0.);
            let [y, z] = self.places[p.first + (lap as usize)];
            let ahead = p.along + lap * p.long - view.flown;
            // At the far end it grows out of nothing.
            let size = p.size * ease((p.long - BEHIND - ahead) / (0.14 * p.long));
            let at = [ahead, f64::from(y) - view.eye.at[1], f64::from(z) - view.eye.at[2]];
            let q = turned(p.turn, p.axis, (p.spin * t) % (2. * TAU));
            (p.shape, [at[0], at[1], at[2], size, q[0], q[1], q[2], q[3]].map(|c| c as f32))
        })
    }

    /// Of how many pictures a frame is made whose `usual` number is this, if the ice moves by `moved` in it: enough for a blur where it
    /// would be a row of copies, as when the eye goes through the rings.
    pub fn pictures(view: &View, moved: [f64; 3], high: u32, usual: usize) -> usize {
        let near = (view.eye.at[2].abs() - DEEP).max(0.008);
        let pixels = dot(moved, moved).sqrt() * view.eye.focal * f64::from(high) / 2. / near;
        if usual == 1 { 1 } else { ((pixels / 4.).ceil() as usize).clamp(usual, 4 * usual) }
    }

    /// How far the ice has moved from `a` to `b`, seen from the eye.
    pub fn moved(a: &View, b: &View) -> [f64; 3] {
        [a.flown - b.flown, a.eye.at[1] - b.eye.at[1], a.eye.at[2] - b.eye.at[2]]
    }
}

/// Where a place is in the picture, in `p` units, and how far ahead it is.
pub fn shown(eye: &Eye, place: [f64; 3]) -> ([f64; 2], f64) {
    let at = [0, 1, 2].map(|k| place[k] - eye.at[k]);
    let far = dot(at, eye.ahead);
    ([eye.focal * dot(at, eye.right) / far, eye.focal * dot(at, eye.up) / far], far)
}

/// Where the moon is when `progress` of the song has been, in a picture so much wider than high.
pub fn moon(progress: f64, aspect: f64) -> [f64; 3] {
    let turn = (MOON_SPAN * (2. * progress - 1.) * (aspect * 9. / 16.).min(1.)).to_radians();
    [-GAP * turn.cos(), GAP * turn.sin(), 0.]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From, to, and whether it is a main one.
    type Drop = (f64, f64, bool);

    /// Songs of all kinds: how long, and their drops.
    fn songs() -> Vec<(f64, Vec<Drop>)> {
        vec![
            (14., vec![(7., 12., true)]),
            (40., vec![]),
            (180., vec![]),
            (200., vec![(48., 76., true), (118., 146., true)]),
            (215., vec![(30., 45., false), (62., 90., true), (99., 104., false), (140., 170., true), (174., 200., true)]),
            (240., vec![(0.5, 20., true), (24., 30., true), (60., 61., false), (100., 128., true), (150., 180., true), (190., 238., true)]),
            (600., vec![(100., 160., true), (300., 330., true), (500., 590., true)]),
        ]
    }

    fn varied(long: f64, drops: &[Drop], seed: f64) -> Flight {
        let flow: Vec<f32> = (0..=(long * 60.) as usize).map(|i| (i as f64 / 60. * 0.9) as f32).collect();
        Flight::new(&Heard { long, drops, body: (0.2 * long, 0.8 * long), flow: &flow }, seed)
    }

    fn flown(long: f64, drops: &[Drop]) -> Flight {
        varied(long, drops, 0.37)
    }

    /// The moon shows how far the song is, so it is in the picture all the time, whatever shots a song is dealt.
    #[test]
    fn the_moon_is_always_in_the_picture() {
        for (long, drops) in songs() {
            for seed in 0..12 {
                let flight = varied(long, &drops, f64::from(seed) / 12.);
                for i in 0..=(long * 10.) as usize {
                    let (t, aspect) = (i as f64 / 10., 16. / 9.);
                    let view = flight.at(t, aspect);
                    let ([x, y], far) = shown(&view.eye, moon(t / long, aspect));
                    let r = view.eye.focal * MOON / far;
                    assert!(far > 0.3 && x.abs() + 0.4 * r < aspect && y.abs() + r < 1., "{long} s song, seed {seed}: at {t} s it is at {x:.2} {y:.2}");
                }
            }
        }
    }

    /// Two moments of a song half a minute apart never look the same: the planet stands elsewhere, is of another size, or is seen from
    /// another height. And something of the view moves all the time.
    #[test]
    fn no_view_comes_twice() {
        // Where the planet's middle is in the picture, how large it is, how the horizon leans, how high the eye is.
        let seen = |v: &View| {
            let ([x, y], far) = shown(&v.eye, [0.; 3]);
            let high = v.eye.at[2];
            [x, y, v.eye.focal / far, 2. * v.eye.right[2], 1.5 * high.signum() * high.abs().sqrt()]
        };
        let off = |a: [f64; 5], b: [f64; 5]| a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
        for (long, drops) in &songs()[3..6] {
            for seed in 0..12 {
                let flight = varied(*long, drops, f64::from(seed) / 12.);
                let views: Vec<_> = (0..*long as usize).map(|t| seen(&flight.at(t as f64, 16. / 9.))).collect();
                let (mut alike, mut pairs, mut still) = (0, 0, 0);
                for (i, a) in views.iter().enumerate() {
                    let later = views[(i + 30).min(views.len())..].iter();
                    pairs += later.len();
                    alike += later.filter(|b| off(*a, **b) < 0.1).count();
                    still += usize::from(i >= 6 && off(*a, views[i - 6]) < 0.012);
                }
                assert!(alike * 100 < pairs, "{long} s song, seed {seed}: {alike} of {pairs} pairs of views are alike");
                assert!(still * 12 < views.len(), "{long} s song, seed {seed}: the view stands still for {still} s");
            }
        }
    }

    /// The sun's edge comes out on a drop's first beat: hidden just before, there just after, and gone again in a long break.
    #[test]
    fn the_sun_rises_on_the_drop() {
        for (long, drops) in songs() {
            let flight = flown(long, &drops);
            let mut end = -99.;
            for &(a, b, main) in &drops {
                if a - end > CLOSE && a > 2. {
                    let [before, after] = [a - 0.02, a + 0.35].map(|t| flight.at(t, 1.78).out);
                    assert!(before < 0.01 || a - end < 8., "{long} s song: {before} before {a}");
                    assert!(after > if main { 0.9 } else { 0.4 }, "{long} s song: {after} after {a}");
                }
                if a - end > 20. {
                    assert!(flight.at(end.max(0.) + 0.6 * (a - end.max(0.)), 1.78).out < 0.01);
                }
                end = b.max(end);
            }
        }
    }

    /// Nothing jumps: neither the eye, nor where it looks, nor the light, nor the sun.
    #[test]
    fn it_is_one_steady_flight() {
        for (long, drops) in songs() {
            let flight = flown(long, &drops);
            let views: Vec<View> = (0..=(long * 60.) as usize).map(|i| flight.at(i as f64 / 60., 1.78)).collect();
            for (i, w) in views.windows(2).enumerate() {
                let t = i as f64 / 60.;
                let off = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
                assert!(off(w[0].eye.at, w[1].eye.at) < 0.006, "{long} s song: the eye jumps at {t:.2}");
                // Degrees a second: 9 at most.
                assert!(off(w[0].eye.ahead, w[1].eye.ahead).to_degrees() * 60. < 9., "{long} s song: it turns too fast at {t:.2}");
                assert!((w[0].flood - w[1].flood).abs() < 0.03 && w[1].flown >= w[0].flown);
                // The sun may leap out on a drop. Behind the planet it goes where it will.
                assert!(off(w[0].sun, w[1].sun).to_degrees() * 60. < 60., "{long} s song: the sun jumps at {t:.2}");
                let e = &w[0].eye;
                assert!(dot(e.right, e.up).abs() < 1e-9 && (dot(cross(e.ahead, e.right), e.up) - 1.).abs() < 1e-9);
            }
        }
    }

    /// The eye flies through the ice and never through a piece of it, and few pieces stand before the moon.
    #[test]
    fn the_way_is_clear() {
        for (long, drops) in &songs()[3..5] {
            let flight = flown(*long, drops);
            let (mut most, mut hidden, mut looked) = (0, 0, 0);
            for i in 0..(long * 4.) as usize {
                let t = i as f64 / 4.;
                let view = flight.at(t, 1.78);
                let ([mx, my], far) = shown(&view.eye, moon(t / long, 1.78));
                // Its upper half: the lower one may stand behind the field of ice.
                let r = 0.5 * view.eye.focal * MOON / far;
                let my = my + r;
                let (mut near, mut before) = (0, 0.);
                for (_, copy) in flight.ice(&view, t) {
                    let at = [0, 1, 2].map(|k| f64::from(copy[k]));
                    let (away, size) = (dot(at, at).sqrt(), f64::from(copy[3]));
                    assert!(away > 1.1 * size, "{long} s song: ice {size:.5} large is {away:.5} away at {t}");
                    near += usize::from(away < 0.02);
                    let ahead = dot(at, view.eye.ahead);
                    if ahead > 0. {
                        let [x, y] = [view.eye.right, view.eye.up].map(|way| view.eye.focal * dot(at, way) / ahead);
                        let s = 0.8 * view.eye.focal * size / ahead;
                        if (x - mx).hypot(y - my) < r + s {
                            before += (s / r).min(1.).powi(2);
                        }
                    }
                }
                most = most.max(near);
                looked += 1;
                hidden += usize::from(before > 0.7);
            }
            assert!(most > 1000, "only {most} pieces are ever near");
            assert!(hidden * 20 < looked, "{long} s song: ice is before the moon in {hidden} of {looked} moments");
        }
    }

    /// Loose ice that is in the picture drifts by. The eye never climbs or sinks past it in a rush.
    #[test]
    fn no_loose_ice_rushes_past() {
        let (long, drops) = &songs()[3];
        for seed in [0.37, 0.8] {
            let flight = varied(*long, drops, seed);
            let mut near = 0;
            for i in 4..(long * 4.) as usize - 4 {
                let t = f64::from(i as u32) / 4.;
                let (view, climbs) = (flight.at(t, 1.78), 2. * (flight.gaze.height.at(t + 0.25) - flight.gaze.height.at(t - 0.25)).abs());
                for (piece, (_, copy)) in flight.pieces.iter().zip(flight.ice(&view, t)).filter(|(p, c)| p.loose && c.1[1].abs() < 1.) {
                    let away = f64::from(copy[0]).hypot(f64::from(copy[2]));
                    near += usize::from(piece.size > 1e-3);
                    assert!(climbs <= 1.1 * PAST * away, "seed {seed}: a piece {away:.4} away at {t} while the eye climbs {climbs:.4} a second");
                }
            }
            assert!(near > 100, "hardly any large loose ice is left: {near}");
        }
    }

    /// It goes under the rings in a long break and is up again when the drop comes. Only there a frame is made of more pictures.
    #[test]
    fn it_dives_under_the_rings_and_is_back_on_the_drop() {
        let (long, drops) = &songs()[3];
        for seed in 0..12 {
            let flight = varied(*long, drops, f64::from(seed) / 12.);
            let height = |t: f64| flight.at(t, 1.78).eye.at[2];
            assert!(height(97.) < -0.03, "{}", height(97.));
            assert!(height(118. - 0.75) < 0. && height(118. - 0.45) > 0. && height(118.) > 0.004, "{}", height(118.));
            let pictures = |t: f64| {
                let (view, later) = (flight.at(t, 1.78), flight.at(t + 0.5 / 60., 1.78));
                Flight::pictures(&view, Flight::moved(&view, &later), 1440, 4)
            };
            assert_eq!([20., 65., 97., 140.].map(pictures), [4; 4]);
            assert!(pictures(117.4) > 4);
        }
    }

    #[test]
    fn the_shader_has_the_same_moon() {
        let scene = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shaders/scenes/first_light.glsl");
        let scene = std::fs::read_to_string(scene).unwrap();
        assert!(scene.contains(&format!("GAP = {GAP:?}, MOON = {MOON:?}, MOON_SPAN = {MOON_SPAN:?};")));
    }
}
