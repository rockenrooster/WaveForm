//! When nothing can render: the engine's own sentences and a way out. No other view shows then.

use eframe::egui::{self, RichText};
use serde_json::json;

use crate::App;
use crate::theme::{self, TEXT};
use crate::views;

impl App {
    pub fn problems(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        egui::CentralPanel::no_frame().frame(egui::Frame::new().inner_margin(egui::Margin::same(16))).show(ui, |ui| {
            theme::card().show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.vertical_centered(|ui| {
                    ui.set_max_width(560.0);
                    ui.add_space(ui.available_height() * 0.22);
                    let (title, lines): (&str, Vec<String>) = match (&self.engine, &self.info_error, &self.info) {
                        (None, _, _) => (
                            "The engine was not found",
                            vec![
                                "WaveForm looks for its engine (the stviz folder and its Python) beside WaveForm.exe. Choose the folder that holds it.".into(),
                            ],
                        ),
                        (_, Some(error), _) => ("The engine did not answer", vec![error.clone()]),
                        (_, None, Some(info)) => ("Nothing can be made yet", info.problems.clone()),
                        (_, None, None) => ("Starting the engine", vec!["Reading the songs and the looks.".into()]),
                    };
                    ui.label(RichText::new(title).font(theme::semibold(theme::HEADING)).color(TEXT));
                    ui.add_space(8.0);
                    for line in &lines {
                        ui.label(RichText::new(line).color(theme::QUIET));
                    }
                    // A folder chosen here that the engine refused says why here (Settings is not open now).
                    if let Some(error) = &self.settings_error {
                        ui.add_space(6.0);
                        ui.label(RichText::new(error).color(theme::ERROR));
                    }
                    if self.loading {
                        // The buttons stay: an engine that never answers (a sleeping network drive) is not a dead end.
                        ui.add_space(12.0);
                        ui.spinner();
                    }
                    ui.add_space(16.0);
                    let problems: Vec<String> = self.info.as_ref().map_or(Vec::new(), |i| i.problems.clone());
                    let songs_missing = problems.iter().any(|p| p.contains("songs folder does not exist") || p.starts_with("No songs"));
                    let videos_wrong = problems.iter().any(|p| p.contains("videos folder"));
                    // Only problems a setting causes are fixed by going back to the defaults (not a missing ffmpeg).
                    let from_settings = self.info_error.as_ref().is_some_and(|e| e.contains("user.json"))
                        || problems.iter().any(|p| p.contains("Unknown quality") || p.contains("folder"));
                    ui.horizontal_wrapped(|ui| {
                        if views::button(ui, "Try again").clicked() {
                            let ctx = ui.ctx().clone();
                            self.connect(&ctx);
                        }
                        if self.engine.is_some() && from_settings && !self.loading {
                            self.reset_button(ui);
                        }
                        if self.engine.is_none()
                            && views::button(ui, "Choose the engine folder…").clicked()
                            && let Some(folder) = rfd::FileDialog::new().set_parent(frame).set_title("The folder with stviz and its Python").pick_folder()
                        {
                            self.engine_folder = Some(folder);
                            let ctx = ui.ctx().clone();
                            self.connect(&ctx);
                        }
                        if songs_missing
                            && views::button(ui, "Choose the songs folder…").clicked()
                            && let Some(folder) = rfd::FileDialog::new().set_parent(frame).set_title("The folder with the songs").pick_folder()
                        {
                            self.set_setting(&["songs_dir"], json!(folder.display().to_string()));
                        }
                        if videos_wrong
                            && views::button(ui, "Choose the videos folder…").clicked()
                            && let Some(folder) = rfd::FileDialog::new().set_parent(frame).set_title("Where the videos go").pick_folder()
                        {
                            self.set_setting(&["output_dir"], json!(folder.display().to_string()));
                        }
                        if views::button(ui, "Open log").on_hover_text("The engine's own account, for when the words above are not enough").clicked() {
                            crate::win::open(&crate::cache::data_dir().join("engine.log").to_string_lossy());
                        }
                        // A release that broke something is fixed by the next one: it must be reachable from here.
                        if let Some(result) = self.updater.last_result().filter(|r| r.can_download) {
                            let label =
                                if self.installing { "Installing the update…".to_string() } else { format!("Install {}", result.latest_version_text) };
                            if ui
                                .add_enabled(!self.installing, egui::Button::new(label))
                                .on_hover_text("Downloads the signed installer, closes WaveForm and installs it; your settings, looks and videos stay")
                                .clicked()
                            {
                                self.install_update(ui.ctx());
                            }
                        }
                    });
                    if let Some(error) = &self.update_error {
                        ui.label(RichText::new(error).font(theme::small()).color(theme::ERROR));
                    }
                });
            });
        });
    }

    /// "Reset the settings", asked once: it takes the folders, reactions, quality and artist name back at once.
    fn reset_button(&mut self, ui: &mut egui::Ui) {
        let asked_id = egui::Id::unique("problems-reset-asked");
        let asked = ui.ctx().data(|d| d.get_temp::<bool>(asked_id)).unwrap_or(false);
        let label = if asked { "Reset every setting?" } else { "Reset the settings…" };
        let hint = "Every setting back to the defaults. A damaged settings file is kept beside it as user.damaged-<date>.json.";
        if views::button(ui, label).on_hover_text(hint).clicked() {
            if asked {
                ui.ctx().data_mut(|d| d.insert_temp(asked_id, false));
                self.loading = true;
                self.settings = json!({});
                self.settings_dirty = Some(std::time::Instant::now());
                self.save_settings_now();
            } else {
                ui.ctx().data_mut(|d| d.insert_temp(asked_id, true));
            }
        }
    }
}
