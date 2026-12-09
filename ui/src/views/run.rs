//! Render: a summary in words, what to do with songs already made, the Render button; while it
//! runs, the song in progress and the finished ones, newest first.

use eframe::egui::{self, Color32, RichText};
use serde_json::json;

use crate::model::{Run, clock, duration_words, size_words};
use crate::theme::{self, CAUTION, ERROR, TEXT};
use crate::views;
use crate::{App, LookMode, Redo, win};

impl App {
    pub fn render_panel(&mut self, ui: &mut egui::Ui) {
        let Some(info) = self.info.clone() else { return };
        theme::column_label(ui, "RENDER");
        let quality = info.quality.clone();
        let chosen: Vec<&crate::model::Song> = info.songs.iter().filter(|s| self.selected.contains(&s.title)).collect();
        let made = chosen.iter().filter(|s| s.done).count();
        let rendering = self.rendering();

        if !rendering {
            let redo = self.redo_in_force();
            let to_make: Vec<&&crate::model::Song> = chosen.iter().filter(|s| !s.done || redo != Redo::Skip).collect();
            let est = info.estimate.get(&quality).copied().unwrap_or_default();
            let seconds: f64 = to_make.iter().map(|s| s.seconds).sum();
            let n = to_make.len();
            ui.label(
                RichText::new(match n {
                    0 => "Nothing to make".to_string(),
                    1 => format!("1 song, {quality} quality"),
                    _ => format!("{n} songs, {quality} quality"),
                })
                .font(theme::semibold(16.0))
                .color(TEXT),
            );
            if n > 0 {
                let minutes = seconds * est.render_x + 15.0 * n as f64;
                let need = seconds * est.mb_per_s;
                views::quiet(ui, format!("about {}, {}", size_words(need), duration_words(minutes)));
                if info.free_bytes > 0.0 && need * 1_048_576.0 > info.free_bytes {
                    ui.label(
                        RichText::new(format!("Only {} free on that drive: not all of them will fit.", size_words(info.free_bytes / 1_048_576.0)))
                            .font(theme::small())
                            .color(CAUTION),
                    );
                }
            } else if chosen.is_empty() {
                views::quiet(ui, "Pick songs on the left.");
            } else {
                views::quiet(ui, "Every song selected is made already.");
            }

            if made > 0 {
                ui.add_space(8.0);
                ui.label(RichText::new(format!("Already made: {made}")).color(TEXT));
                let keep_ok = self.mode == LookMode::Fits;
                // What is shown is what will be done; the choice itself is kept for "Fits each song".
                let mut shown = redo;
                ui.radio_value(&mut shown, Redo::Skip, "Skip them").on_hover_text("Leave their videos as they are");
                ui.radio_value(&mut shown, Redo::New, "Make again, new look").on_hover_text("Make them again; the look is picked again");
                ui.add_enabled_ui(keep_ok, |ui| {
                    ui.radio_value(&mut shown, Redo::Keep, "Make again, same look")
                        .on_hover_text("Make them again with the world, ring and seed they have, on today's engine")
                        .on_disabled_hover_text("Only with \"Fits each song\": another look was asked for");
                });
                if shown != redo {
                    self.redo = shown;
                }
            }
            ui.add_space(12.0);
            let can = n > 0 && self.engine.is_some() && !self.installing;
            let response = views::primary_button(ui, "Render", can, false);
            let response = if can {
                response.on_hover_text("Start making the videos")
            } else if self.installing {
                response.on_hover_text("An update is being installed")
            } else {
                response.on_hover_text("Pick songs that need a video first")
            };
            if response.clicked() && can {
                self.start_render(&info, to_make.iter().map(|s| s.title.clone()).collect());
            }
        } else {
            let label = if self.stop_asked { "Stop the render?" } else { "Stop" };
            if views::primary_button(ui, label, true, true).on_hover_text("Stop after asking once; the song in progress is not saved").clicked() {
                // The second click of a double-click is not the answer to the question it raised.
                let considered = self.stop_asked_at.is_some_and(|at| at.elapsed() > std::time::Duration::from_millis(500));
                if self.stop_asked && !considered {
                } else if self.stop_asked {
                    if let Some(run) = self.run.as_mut() {
                        run.stopped = true;
                    }
                    if let Some(engine) = &self.engine {
                        engine.stop();
                    }
                    self.stop_asked = false;
                } else {
                    self.stop_asked = true;
                    self.stop_asked_at = Some(std::time::Instant::now());
                }
            }
            if self.stop_asked && views::button(ui, "Keep going").clicked() {
                self.stop_asked = false;
            }
        }

        ui.add_space(12.0);
        // How it ended goes above the list of finished songs, which takes the rest of the column.
        if let Some(run) = self.run.as_ref().filter(|r| r.ended) {
            let words = match (run.stopped, run.error.is_some(), run.rendered, run.failed) {
                (true, _, r, _) => format!("Stopped. {r} made."),
                (false, true, r, _) => format!("Ended with an error. {r} made."),
                (false, false, 1, 0) => format!("Done. 1 video in {}", run.output_dir),
                (false, false, r, 0) => format!("Done. {r} videos in {}", run.output_dir),
                (false, false, r, f) => format!("Done. {r} made, {f} failed."),
            };
            ui.horizontal_wrapped(|ui| {
                views::quiet(ui, words);
            });
            if let Some(error) = &run.error {
                ui.label(RichText::new(error).font(theme::small()).color(ERROR));
            }
            let folder = run.output_dir.clone();
            ui.horizontal(|ui| {
                if !folder.is_empty() && views::button(ui, "Open folder").clicked() {
                    win::open(&folder);
                }
                if (run.error.is_some() || run.failed > 0)
                    && views::button(ui, "Open log").on_hover_text("The engine's own account of what went wrong").clicked()
                {
                    win::open(&crate::cache::data_dir().join("engine.log").to_string_lossy());
                }
            });
            ui.add_space(8.0);
        }
        if let Some(run) = self.run.as_ref() {
            self.run_view(ui, run);
        }
    }

    /// "Same look" only goes with "Fits each song" (the engine refuses a look with keep).
    fn redo_in_force(&self) -> Redo {
        if self.mode != LookMode::Fits && self.redo == Redo::Keep { Redo::New } else { self.redo }
    }

    pub fn start_render(&mut self, info: &crate::model::Info, songs: Vec<String>) {
        // A change made a moment ago goes out first; the engine starts once it is written.
        self.save_settings_now();
        self.save_drops_now();
        let Some(engine) = &self.engine else { return };
        engine.stop_stills(); // the render needs the GPU; the pictures are asked for again after it
        self.pending.clear();
        let look = match self.mode {
            LookMode::Fits => "random".to_string(),
            LookMode::Default => "default".to_string(),
            LookMode::Pick => self.picked.clone(),
        };
        let redo = match self.redo_in_force() {
            Redo::Skip => "skip",
            Redo::New => "new",
            Redo::Keep => "keep",
        };
        self.runs += 1;
        engine.render(self.runs, json!({"songs": songs, "look": look, "redo": redo}));
        let video_fps = info.qualities.get(&info.quality).map_or(60.0, |q| q.fps as f64);
        self.run = Some(Run {
            id: self.runs,
            songs,
            quality: info.quality.clone(),
            output_dir: info.output_dir.clone(),
            current: None,
            finished: Vec::new(),
            rendered: 0,
            failed: 0,
            ended: false,
            stopped: false,
            error: None,
            lengths: info.songs.iter().map(|s| (s.title.clone(), s.seconds)).collect(),
            video_fps,
        });
    }

    fn run_view(&self, ui: &mut egui::Ui, run: &Run) {
        if let Some(current) = &run.current {
            ui.add(egui::Label::new(RichText::new(&current.title).font(theme::semibold(15.0)).color(TEXT)).truncate());
            match &current.look {
                None => {
                    views::quiet(ui, "Listening to the song");
                    let (rect, _) = ui.allocate_exact_size(egui::Vec2::new(ui.available_width(), 8.0), egui::Sense::hover());
                    views::placeholder(ui, rect, "", 4);
                }
                Some(text) => {
                    // "ocean + ring spikes | colours from the cover | seed ..." -> its first part.
                    let short = text.split(" | ").next().unwrap_or(text).replace(" + ring ", ", ring ");
                    views::quiet(ui, short).on_hover_text(text);
                    let target = if current.frames > 0.0 { (current.frame / current.frames) as f32 } else { 0.0 };
                    let shown = ui.ctx().animate_value_with_time(egui::Id::unique(("bar", current.index)), target, 0.4);
                    ui.horizontal(|ui| {
                        ui.set_width(ui.available_width());
                        let pct = format!("{:>3.0} %", shown * 100.0);
                        let w = ui.available_width() - 48.0;
                        ui.allocate_ui(egui::Vec2::new(w, 12.0), |ui| views::progress_bar(ui, shown));
                        ui.label(RichText::new(pct).font(theme::small()).color(TEXT));
                    });
                    match run.time_left() {
                        Some((song, all)) if current.of > 1 => views::quiet(ui, format!("{:.0} fps · {} left · all: {}", current.fps, clock(song), clock(all))),
                        Some((song, _)) => views::quiet(ui, format!("{:.0} fps · {} left", current.fps, clock(song))),
                        None => views::quiet(ui, "Starting the picture"),
                    };
                }
            }
            views::quiet(ui, format!("Song {} of {}", current.index, current.of));
            ui.add_space(8.0);
        }
        if run.finished.is_empty() {
            return;
        }
        egui::ScrollArea::vertical().id_salt("finished").auto_shrink([false, true]).show(ui, |ui| {
            for (i, done) in run.finished.iter().enumerate().rev() {
                self.finished_row(ui, (run.id, i), done);
            }
        });
    }

    /// `key`: the render and the row, so a row of the next render does not open as this one was left.
    fn finished_row(&self, ui: &mut egui::Ui, key: (u64, usize), done: &crate::model::Finished) {
        let ok = done.path.is_some();
        // A dot: quiet when made, amber when it flashes too much, red when it failed.
        let color = if !ok {
            ERROR
        } else if done.flash_over_s > 0.0 {
            CAUTION
        } else {
            theme::CYAN.gamma_multiply(0.8)
        };
        let id = egui::Id::unique(("finished", key));
        let open = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        let response = ui
            .horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(egui::Vec2::new(10.0, 16.0), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 4.0, color);
                // A long title is cut, not the time beside it.
                let room = ui.available_width() - if ok { 52.0 } else { 0.0 };
                ui.allocate_ui_with_layout(egui::Vec2::new(room.max(40.0), 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(&done.title).color(TEXT)).truncate()).on_hover_text(&done.title);
                });
                if ok {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        views::quiet(ui, clock(done.seconds)).on_hover_text("How long it took to make");
                    });
                }
            })
            .response
            .interact(egui::Sense::click());
        let response = if !ok {
            response
        } else if done.flash_over_s > 0.0 {
            response.on_hover_text(format!(
                "Flashes up to {:.1} a second for {:.1} s; make it again with another look for a calmer one.",
                done.flash, done.flash_over_s
            ))
        } else {
            response.on_hover_text("Click for Play and Show in folder")
        };
        if response.hovered() {
            ui.painter().rect_filled(response.rect.expand(2.0), 4, Color32::from_white_alpha(6));
        }
        if response.clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(id, !open));
        }
        if let Some(message) = &done.message {
            ui.label(RichText::new(message).font(theme::small()).color(ERROR));
        }
        if open && let Some(path) = &done.path {
            ui.horizontal(|ui| {
                if views::button(ui, "Play").on_hover_text("Open in the system's player").clicked() {
                    win::open(path);
                }
                if views::button(ui, "Show in folder").clicked() {
                    win::show_in_folder(path);
                }
            });
        }
    }
}
