//! The live preview: the look on the Look column's large picture, moving with the song while it plays. The engine's `api live` process
//! draws the picture of any moment it is asked for. A thread asks it for the one of where the sound is, one after another as the window
//! takes them, so a minimized window or a slow graphics card asks for fewer. The sound is `sound::SongSound`, whose position is the sound
//! card's own clock: the picture follows the sound and never runs off it.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::engine::{Location, log};
use crate::model::Song;
use crate::sound::SongSound;
use crate::theme::{self, CYAN, HAIRLINE_HOVER, QUIET, TEXT, VIOLET};
use crate::views;
use crate::win::Job;
use crate::{App, Moment};

/// A paused preview lets go of the engine's process and of the song in memory after this long.
const REST: Duration = Duration::from_secs(180);
/// Played from this long before the first drop when "drop" is chosen under the picture.
const BEFORE_DROP_S: f64 = 5.0;
/// The bar over the picture's foot.
const BAR_H: f32 = 34.0;

/// What the engine says of the song it is ready to draw.
#[derive(Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Told {
    pub seconds: f64,
    /// (second, main) of each drop in the picture.
    pub drops: Vec<(f64, bool)>,
    /// The moments the still pictures show.
    pub moments: Moments,
}

#[derive(Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Moments {
    pub calm: f64,
    pub groove: f64,
    pub drop: f64,
}

impl Told {
    /// Where the song starts to play for a moment chosen under the picture: a little before the first drop.
    fn start(&self, moment: Moment) -> f64 {
        match moment {
            Moment::Calm => self.moments.calm,
            Moment::Groove => self.moments.groove,
            Moment::Drop => {
                let first = self.drops.iter().find(|d| d.1).or(self.drops.first()).map_or(self.moments.drop, |d| d.0);
                (first - BEFORE_DROP_S).max(0.0)
            }
        }
    }
}

struct Frame {
    t: f64,
    size: [usize; 2],
    px: Vec<u8>,
}

/// What the window and the thread that talks to the engine tell each other.
#[derive(Default)]
struct Wire {
    stop: bool,
    /// Another look, song or setting to show: the request, not sent yet.
    show: Option<Value>,
    /// The engine can draw what was asked for last.
    ready: bool,
    /// Where the sound is: this second, at that moment, and whether it runs on.
    clock: Option<(f64, Instant, bool)>,
    /// The place was changed by hand while the sound stands: one picture of it.
    moved: bool,
    /// How far ahead of the sound a picture is asked for: what it takes to draw it and bring it to the screen.
    lead: f64,
    /// The newest picture, until the window takes it: only then the next is asked for.
    frame: Option<Frame>,
    told: Option<Result<Told, String>>,
}

/// The engine's `api live` process and the thread that asks it. Dropped, both end.
struct Link {
    wire: Arc<(Mutex<Wire>, Condvar)>,
    job: Arc<Job>,
}

fn held(wire: &(Mutex<Wire>, Condvar)) -> MutexGuard<'_, Wire> {
    wire.0.lock().unwrap_or_else(|e| e.into_inner())
}

impl Link {
    fn start(location: Location, ctx: egui::Context) -> Option<Link> {
        let job = Arc::new(Job::new()?);
        let wire: Arc<(Mutex<Wire>, Condvar)> = Arc::default();
        let link = Link { wire: wire.clone(), job: job.clone() };
        std::thread::spawn(move || {
            if let Err(why) = talk(&location, &wire, &job, &ctx) {
                let mut w = held(&wire);
                if !w.stop {
                    log(&format!("engine live: {why}"));
                    w.told = Some(Err(why));
                    drop(w);
                    ctx.request_repaint();
                }
            }
        });
        Some(link)
    }

    fn show(&self, request: Value) {
        let mut w = held(&self.wire);
        (w.show, w.ready, w.frame) = (Some(request), false, None);
        self.wire.1.notify_all();
    }

    /// Where the sound is now. moved: it was put there by hand.
    fn clock(&self, t: f64, runs: bool, moved: bool) {
        let mut w = held(&self.wire);
        w.clock = Some((t, Instant::now(), runs));
        w.moved |= moved;
        self.wire.1.notify_all();
    }

    /// The newest picture, taken: the next is asked for. now: where the sound is, to ask the next one that much further ahead.
    fn take(&self, now: Option<f64>) -> Option<Frame> {
        let mut w = held(&self.wire);
        let frame = w.frame.take()?;
        if let Some(now) = now {
            w.lead = (w.lead + 0.12 * (now - frame.t)).clamp(0.0, 0.25);
        }
        self.wire.1.notify_all();
        Some(frame)
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        held(&self.wire).stop = true;
        self.wire.1.notify_all();
        self.job.kill();
    }
}

/// The thread: a line to the engine, its answer back, until the preview is closed.
fn talk(location: &Location, wire: &(Mutex<Wire>, Condvar), job: &Job, ctx: &egui::Context) -> Result<(), String> {
    let mut child = location.command("live").spawn().map_err(|e| format!("the engine could not start: {e}"))?;
    job.assign(&child);
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else { return Err("the engine's pipes could not be opened".into()) };
    let stderr = child.stderr.take().map(|mut pipe| {
        std::thread::spawn(move || {
            let mut said = String::new();
            let _ = pipe.read_to_string(&mut said);
            said
        })
    });
    let mut stdout = BufReader::with_capacity(1 << 20, stdout);
    let mut size = [0usize; 2];
    let ended = loop {
        let line = {
            let mut w = held(wire);
            loop {
                if w.stop {
                    break None;
                }
                if let Some(show) = w.show.take() {
                    size = [&show["width"], &show["height"]].map(|v| v.as_u64().unwrap_or(0) as usize);
                    break Some(show.to_string());
                }
                if let (true, true, Some((t, at, runs))) = (w.ready, w.frame.is_none(), w.clock)
                    && (runs || w.moved)
                {
                    w.moved = false;
                    let t = if runs { t + at.elapsed().as_secs_f64() + w.lead } else { t };
                    break Some(format!("{{\"t\": {t:.4}}}"));
                }
                w = wire.1.wait(w).unwrap_or_else(|e| e.into_inner());
            }
        };
        let Some(line) = line else { break Ok(()) };
        if stdin.write_all(line.as_bytes()).and_then(|()| stdin.write_all(b"\n")).and_then(|()| stdin.flush()).is_err() {
            break Err("the engine stopped");
        }
        let mut head = Vec::new();
        if stdout.read_until(b'\n', &mut head).unwrap_or(0) == 0 {
            break Err("the engine stopped");
        }
        let answer: Value = serde_json::from_slice(&head).unwrap_or_default();
        let picture = match answer["event"].as_str() {
            Some("frame") => {
                let mut px = vec![0u8; answer["bytes"].as_u64().unwrap_or(0) as usize];
                if stdout.read_exact(&mut px).is_err() {
                    break Err("the engine stopped");
                }
                Some(Frame { t: answer["t"].as_f64().unwrap_or(0.0), size, px })
            }
            _ => None,
        };
        let mut w = held(wire);
        if w.show.is_some() {
            continue; // of the look before
        }
        match picture {
            Some(f) if f.px.len() == 3 * f.size[0] * f.size[1] && !f.px.is_empty() => w.frame = Some(f),
            Some(_) => {}
            None if answer["event"] == "ready" => {
                (w.ready, w.moved) = (true, true);
                w.told = Some(serde_json::from_value(answer).map_err(|e| e.to_string()));
            }
            None => w.told = Some(Err(answer["message"].as_str().unwrap_or("the engine gave an answer that is none").to_string())),
        }
        drop(w);
        ctx.request_repaint();
    };
    drop(stdin);
    job.kill();
    let _ = child.wait();
    let said = stderr.and_then(|t| t.join().ok()).unwrap_or_default();
    ended.map_err(|e| {
        let why = said.trim().lines().last().unwrap_or("").to_string();
        if why.is_empty() { e.to_string() } else { format!("{e}: {why}") }
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Start {
    /// The moment chosen under the picture.
    Moment,
    At(f64),
}

#[derive(Default)]
pub struct Preview {
    /// The song, and the picture that stands for all that is shown (App::still's file: the look, its variation, the colours, the settings).
    /// None: the preview is closed.
    shown: Option<(String, PathBuf)>,
    pub sound: SongSound,
    link: Option<Link>,
    told: Option<Told>,
    error: Option<String>,
    picture: Option<egui::TextureHandle>,
    /// `picture` is of what is shown, not of the look before.
    fresh: bool,
    /// The song plays from here as soon as the sound and the engine are ready.
    start: Option<Start>,
    moment: Option<Moment>,
    /// It has stood still since.
    rested: Option<Instant>,
}

impl Preview {
    pub fn open(&self) -> bool {
        self.shown.is_some()
    }

    /// Lets go of everything: the engine's process, the song in memory, the picture.
    pub fn close(&mut self) {
        *self = Preview::default();
    }

    pub fn playing(&self) -> bool {
        self.sound.playing()
    }

    /// As if the engine had said `told` and the sound played at `t`: for the tests, and a picture of the window.
    #[cfg(test)]
    pub fn pretend(&mut self, told: Told, t: f64) {
        (self.told, self.error, self.start, self.sound.fake_at) = (Some(told), None, None, Some(t));
    }

    fn told_clock(&self, moved: bool) {
        if let (Some(link), Some(t)) = (&self.link, self.sound.now()) {
            link.clock(t, self.sound.playing(), moved);
        }
    }

    /// To second `t` of the song: on from there while it plays, a picture of it while it stands.
    fn go_to(&mut self, t: f64) {
        let t = t.clamp(0.0, self.length());
        if self.start.is_some() {
            self.start = Some(Start::At(t)); // still getting ready
        } else if self.sound.fake_at.is_some() {
            self.sound.fake_at = Some(t);
        } else if self.sound.playing() {
            self.sound.play(t);
        } else if let Some(p) = self.sound.player() {
            p.set_position(t);
        }
        self.told_clock(true);
    }

    fn length(&self) -> f64 {
        self.sound.seconds().or(self.told.as_ref().map(|t| t.seconds)).unwrap_or(0.0)
    }

    fn play_or_pause(&mut self) {
        if self.start.take().is_some() {
            return; // it was about to start
        }
        if self.sound.playing() {
            self.sound.pause();
        } else {
            let at = self.sound.now().unwrap_or(0.0);
            self.start = Some(Start::At(if at >= self.length() - 0.05 { 0.0 } else { at }));
        }
        self.told_clock(false);
    }

    /// What happens with time, open or not looked at: the sound and the engine ready, the song's end, a preview left standing.
    fn tick(&mut self, ctx: &egui::Context, moment: Moment) {
        self.sound.tick(ctx);
        if let Some(told) = self.link.as_ref().and_then(|l| held(&l.wire).told.take()) {
            match told {
                Ok(told) => (self.told, self.error) = (Some(told), None),
                Err(why) => (self.error, self.start) = (Some(why), None),
            }
        }
        if let Some(why) = self.sound.failed() {
            self.error = Some(format!("the song cannot be played: {why}"));
            self.start = None;
        }
        // Another moment chosen under the picture: there.
        if let (Some(told), Some(before)) = (&self.told, self.moment)
            && before != moment
        {
            let t = told.start(moment);
            self.go_to(t);
        }
        self.moment = Some(moment);
        if let (Some(start), Some(told), true) = (self.start, &self.told, self.sound.ready()) {
            let t = match start {
                Start::Moment => told.start(moment),
                Start::At(t) => t,
            };
            self.start = None;
            self.sound.play(t);
        }
        self.told_clock(false);
        if self.sound.playing() {
            self.rested = None;
            ctx.request_repaint();
        } else if self.start.is_none() {
            let since = *self.rested.get_or_insert_with(Instant::now);
            if since.elapsed() > REST {
                self.close();
            } else {
                ctx.request_repaint_after(REST);
            }
        }
    }
}

impl App {
    /// Called from `logic`: also while the window is minimized.
    pub(crate) fn live_tick(&mut self, ctx: &egui::Context) {
        if !self.live.open() {
            return;
        }
        if self.settings_open || self.drops.open || self.lyrics.open || self.colors.open {
            self.live.close(); // a sheet is over it, some with a sound of their own
            return;
        }
        self.live.tick(ctx, self.moment);
    }

    /// What the engine is asked to show: as a picture of it is asked for (Engine::stills), without the moment.
    fn live_request(&self, song: &Song, look: &str, wide: bool) -> Value {
        let with = self.variation(song, look);
        let (w, h) = if wide { (960, 540) } else { (640, 360) };
        json!({
            "song": song.file, "look": look, "colors": self.colors_for(song), "seed": with.seed, "ring": with.ring, "palette": with.palette,
            "mood": with.mood, "mood_scale": with.scale, "width": w, "height": h, "samples": 2,
        })
    }

    /// The large picture `pic`, of `look` on `song`: the still `ready` or on its way (as views::picture draws it), or the live one, and what
    /// plays it.
    #[allow(clippy::too_many_arguments)]
    pub fn live_picture(&mut self, ui: &mut egui::Ui, pic: Rect, song: &Song, look: &str, ready: Option<&std::path::Path>, label: &str, dim: f32, waiting: bool) {
        let ctx = ui.ctx().clone();
        let wide = pic.width() * ctx.pixels_per_point() > 760.0;
        // All that makes the picture, whatever the moment.
        let key = (song.title.clone(), self.still(song, look, Moment::Drop));
        if self.live.shown.as_ref().is_some_and(|s| s.0 != key.0) {
            self.live.close(); // another song
        }
        if self.live.shown.as_ref().is_some_and(|s| s.1 != key.1) && self.settings_settled() {
            // The same song in another look, colour or setting: the sound goes on.
            let request = self.live_request(song, look, wide);
            if let Some(link) = &self.live.link {
                link.show(request);
            }
            (self.live.shown, self.live.fresh, self.live.error) = (Some(key.clone()), false, None);
        }
        let now = self.live.sound.now().filter(|_| self.live.sound.playing());
        if let Some(f) = self.live.link.as_ref().and_then(|l| l.take(now)) {
            let image = egui::ColorImage::from_rgb(f.size, &f.px);
            match &mut self.live.picture {
                Some(t) if t.resolution() == f.size => t.set(image, egui::TextureOptions::LINEAR),
                slot => *slot = Some(ctx.load_texture("live preview", image, egui::TextureOptions::LINEAR)),
            }
            self.live.fresh = true;
        }
        match self.live.picture.as_ref().filter(|_| self.live.open() && (self.live.fresh || ready.is_none())) {
            Some(t) => {
                let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                ui.painter().add(egui::epaint::RectShape::filled(pic, theme::R_PANEL, Color32::WHITE).with_texture(t.id(), whole));
            }
            None => views::picture(ui, pic, ready, label, theme::R_PANEL, dim, waiting),
        }
        self.live_controls(ui, pic, song, look, key, wide);
    }

    fn live_controls(&mut self, ui: &mut egui::Ui, pic: Rect, song: &Song, look: &str, key: (String, PathBuf), wide: bool) {
        let open = self.live.open();
        let ctx = ui.ctx().clone();
        // Space, when nothing else has the keyboard.
        let free = !ctx.text_edit_focused() && ctx.memory(|m| m.focused()).is_none() && !egui::Popup::is_any_open(&ctx);
        let space = free && ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Space, pressed: true, repeat: false, modifiers, .. } if modifiers.is_none())));
        let playing = self.live.sound.playing() || self.live.start.is_some();
        let bar = Rect::from_min_max(Pos2::new(pic.left(), pic.bottom() - BAR_H), pic.max);
        if open {
            let foot = egui::CornerRadius { nw: 0, ne: 0, sw: theme::R_PANEL, se: theme::R_PANEL };
            ui.painter().rect_filled(bar, foot, theme::BG.gamma_multiply(0.80));
        }
        let at = Pos2::new(pic.left() + 20.0, bar.center().y);
        let (name, tip) = match (open, playing) {
            (false, _) => ("Play the look with the song", "Plays this look with the song (Space)"),
            (true, true) => ("Pause the preview", "Pause (Space)"),
            (true, false) => ("Play on", "Play on from here (Space)"),
        };
        let button = views::corner_button(ui, egui::Id::unique("live play"), at, name, true, |p, c, color| {
            if playing {
                for x in [-3.0, 3.0] {
                    p.vline(c.x + x, c.y - 4.5..=c.y + 4.5, Stroke::new(2.5, color));
                }
            } else {
                p.add(Shape::convex_polygon(vec![c + Vec2::new(-3.5, -5.5), c + Vec2::new(6.0, 0.0), c + Vec2::new(-3.5, 5.5)], color, Stroke::NONE));
            }
        });
        // A development aid for screenshots: WAVEFORM_LIVE=61.5 shows the preview as playing at that second, without a sound.
        static AID: std::sync::Once = std::sync::Once::new();
        if let Some(t) = std::env::var("WAVEFORM_LIVE").ok().and_then(|t| t.parse::<f64>().ok()) {
            AID.call_once(|| {
                self.live_open(&ctx, song, look, key.clone(), wide);
                (self.live.start, self.live.sound.fake_at) = (None, Some(t));
            });
        }
        if button.on_hover_text(tip).clicked() || space {
            if open {
                self.live.play_or_pause();
            } else {
                self.live_open(&ctx, song, look, key, wide);
            }
        }
        if !open {
            return;
        }

        // Where the song is, its loudness and its drops, to move in.
        let small = theme::small();
        let length = self.live.length();
        let now = match (self.live.start, &self.live.told) {
            (Some(Start::At(t)), _) => t,
            (Some(Start::Moment), Some(told)) => told.start(self.moment),
            _ => self.live.sound.now().unwrap_or(0.0),
        };
        let close = Pos2::new(pic.right() - 20.0, bar.center().y);
        let out = views::corner_button(ui, egui::Id::unique("live close"), close, "Close the preview", false, |p, c, color| {
            for d in [Vec2::new(4.0, 4.0), Vec2::new(4.0, -4.0)] {
                p.line_segment([c - d, c + d], Stroke::new(1.6, color));
            }
        });
        if out.on_hover_text("Back to the still picture").clicked() {
            self.live.close();
            return;
        }
        let note = match (&self.live.error, &self.live.told) {
            (Some(why), _) => Some((why.clone(), theme::ERROR)),
            (None, None) => Some(("Getting the look ready…".to_string(), QUIET)),
            _ if !self.live.sound.ready() => Some(("Getting the song ready…".to_string(), QUIET)),
            _ => None,
        };
        let left = at.x + 20.0;
        if let Some((text, color)) = note {
            let room = Rect::from_min_max(Pos2::new(left, bar.top()), Pos2::new(close.x - 16.0, bar.bottom()));
            let line = ui.painter().with_clip_rect(room).text(room.left_center(), Align2::LEFT_CENTER, &text, small, color);
            if line.right() > room.right() {
                ui.interact(room, egui::Id::unique("live note"), Sense::hover()).on_hover_text(text);
            }
            return;
        }
        let clock = format!("{} / {}", crate::model::clock(now), crate::model::clock(length));
        let clock = ui.painter().text(Pos2::new(left, bar.center().y), Align2::LEFT_CENTER, clock, small, TEXT);
        let strip = Rect::from_min_max(Pos2::new(left.max(clock.right()) + 12.0, bar.top() + 6.0), Pos2::new(close.x - 20.0, bar.bottom() - 6.0));
        if strip.width() < 40.0 || length <= 0.0 {
            return;
        }
        let x_of = |t: f64| strip.left() + (t / length).clamp(0.0, 1.0) as f32 * strip.width();
        let response = ui.interact(strip.expand2(Vec2::new(4.0, 6.0)), egui::Id::unique("live strip"), Sense::click_and_drag());
        response.widget_info(|| egui::WidgetInfo::slider(true, now, "Place in the song"));
        let painter = ui.painter();
        let (level, columns) = (&self.live.sound.level, strip.width() as usize);
        for c in 0..columns {
            let v = if level.is_empty() { 0.15 } else { level[(c * level.len() / columns).min(level.len() - 1)] };
            let x = strip.left() + c as f32 + 0.5;
            let half = 1.0 + 0.5 * (strip.height() - 4.0) * v;
            let color = if x <= x_of(now) { theme::accent_at(v * v) } else { HAIRLINE_HOVER };
            painter.vline(x, strip.center().y - half..=strip.center().y + half, Stroke::new(1.0, color.gamma_multiply(0.85)));
        }
        for &(t, main) in self.live.told.iter().flat_map(|t| &t.drops) {
            painter.vline(x_of(t), strip.y_range(), Stroke::new(1.5, if main { VIOLET } else { CYAN }));
        }
        painter.vline(x_of(now), strip.y_range().expand(3.0), Stroke::new(1.5, Color32::WHITE));
        if let Some(p) = response.interact_pointer_pos().filter(|_| response.clicked() || response.dragged()) {
            let t = ((p.x - strip.left()) / strip.width()).clamp(0.0, 1.0) as f64 * length;
            // Dragged, the sound follows once the pointer has moved on by a step it can be heard at.
            if response.clicked() || response.drag_stopped() || (t - now).abs() > 0.25 {
                self.live.go_to(t);
            }
        }
        response.on_hover_text("The song, with its drops. Click or drag to go there");
    }

    fn live_open(&mut self, ctx: &egui::Context, song: &Song, look: &str, key: (String, PathBuf), wide: bool) {
        self.live.close();
        let request = self.live_request(song, look, wide);
        self.live.sound.fetch(self.engine.as_ref(), &song.title);
        self.live.link = self.engine.as_ref().and_then(|e| Link::start(e.location.clone(), ctx.clone()));
        match &self.live.link {
            Some(link) => link.show(request),
            None => self.live.error = Some("the engine is not running".into()),
        }
        (self.live.shown, self.live.start) = (Some(key), Some(Start::Moment));
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told() -> Told {
        serde_json::from_value(json!({
            "event": "ready", "look": "emblem", "seconds": 180.0, "drops": [[40.0, false], [61.0, true], [120.0, true]],
            "moments": {"calm": 12.0, "groove": 33.0, "drop": 65.0}
        }))
        .unwrap()
    }

    #[test]
    fn it_starts_where_the_chosen_moment_is() {
        assert_eq!([Moment::Calm, Moment::Groove, Moment::Drop].map(|m| told().start(m)), [12.0, 33.0, 56.0], "drop: 5 s before the first main one");
        assert_eq!(Told { drops: vec![], ..told() }.start(Moment::Drop), 60.0, "no drop: before the busiest part");
        assert_eq!(Told { drops: vec![(3.0, true)], ..told() }.start(Moment::Drop), 0.0);
    }

    /// The picture is asked for that much ahead of the sound that it comes on time; only the newest look's are taken.
    #[test]
    fn the_window_and_the_engines_thread_keep_step() {
        let link = Link { wire: Arc::default(), job: Arc::new(Job::new().unwrap()) };
        link.show(json!({"song": "a"}));
        let frame = |t: f64| Frame { t, size: [1, 1], px: vec![0; 3] };
        for _ in 0..200 {
            let lead = held(&link.wire).lead;
            held(&link.wire).frame = Some(frame(10.0 + lead)); // asked for at 10.0
            link.take(Some(10.04)); // on the screen 40 ms later
        }
        assert!((held(&link.wire).lead - 0.04).abs() < 1e-3);
        link.clock(12.0, false, true);
        held(&link.wire).frame = Some(frame(1.0));
        link.show(json!({"song": "b"}));
        let w = held(&link.wire);
        assert!(w.frame.is_none() && !w.ready && w.moved && w.show.as_ref().unwrap()["song"] == "b");
    }

    /// With the engine itself: a second of a song at the pace of its sound, each picture near where the sound is by then, another look
    /// without a new start, and nothing left behind.
    #[test]
    #[ignore = "starts the engine: needs a graphics card"]
    fn the_engine_keeps_step_with_the_sound() {
        let root = std::env::var_os("WAVEFORM_TEST_ROOT").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".."));
        let location = Location::at(&root).expect("an engine folder");
        let song = std::env::temp_dir().join(format!("waveform-live-{}.wav", std::process::id()));
        assert!(std::process::Command::new(&location.program).args(["dev", "synth-song"]).arg(&song).arg("24").status().unwrap().success());
        let link = Link::start(location, egui::Context::default()).unwrap();
        let show = |look: &str| json!({"song": song, "look": look, "seed": 0.42, "width": 640, "height": 360, "samples": 2});
        let ready = |link: &Link| {
            let began = Instant::now();
            loop {
                if let Some(told) = held(&link.wire).told.take() {
                    return told.unwrap();
                }
                assert!(began.elapsed() < Duration::from_secs(60), "the engine says nothing");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        link.show(show("emblem"));
        assert!((ready(&link).seconds - 24.0).abs() < 1.0);
        for look in ["emblem", "skyline"] {
            if look != "emblem" {
                link.show(show(look));
                ready(&link);
            }
            let (began, mut late, mut last) = (Instant::now(), Vec::new(), None);
            let now = || 10.0 + began.elapsed().as_secs_f64();
            while began.elapsed() < Duration::from_millis(1500) {
                link.clock(now(), true, false);
                if let Some(f) = link.take(Some(now())) {
                    assert_eq!((f.size, f.px.len()), ([640, 360], 640 * 360 * 3));
                    late.push(now() - f.t);
                    last = Some(f);
                }
                std::thread::sleep(Duration::from_millis(16)); // the window's own pace
            }
            let end = &late[late.len() / 2..];
            let off = end.iter().map(|x| x.abs()).sum::<f64>() / end.len() as f64;
            eprintln!("{look}: {} pictures in 1.5 s, {:.0} ms from the sound on average", late.len(), 1000.0 * off);
            assert!(late.len() > 30 && off < 0.04 && last.unwrap().px.iter().any(|v| *v > 60), "{late:?}");
        }
        let job = link.job.clone();
        drop(link);
        assert!(job.killed());
        std::fs::remove_file(&song).unwrap();
    }

    /// Play, pause, another moment, the strip and the end, on a sound that needs no device.
    #[test]
    fn play_pause_and_places() {
        let ctx = egui::Context::default();
        let mut p = Preview { shown: Some(("A".into(), PathBuf::new())), told: Some(told()), start: Some(Start::Moment), ..Default::default() };
        p.tick(&ctx, Moment::Drop);
        assert_eq!(p.start, Some(Start::Moment), "waits for the song");
        p.play_or_pause();
        assert_eq!(p.start, None, "Pause before it began");
        p.start = Some(Start::Moment);
        p.go_to(200.0);
        assert_eq!(p.start, Some(Start::At(180.0)), "a place chosen meanwhile, inside the song");
        p.sound.fake_at = Some(50.0);
        p.start = None;
        assert!(p.playing());
        p.play_or_pause();
        assert!(!p.playing());
        p.sound.fake_at = None;
        p.play_or_pause();
        assert_eq!(p.start, Some(Start::At(0.0)));
        p.close();
        assert!(!p.open() && p.told.is_none());
    }
}
