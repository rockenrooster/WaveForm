//! When nothing can render: the engine's own sentences and a way out. No other view shows then.

use eframe::egui::{self, RichText};
use serde_json::json;

use crate::App;
use crate::theme::{self, TEXT};
use crate::views;

impl App {
    pub fn problems(&mut self, ui: &mut egui::Ui) {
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
                        ui.add_space(12.0);
                        ui.spinner();
                        return;
                    }
                    ui.add_space(16.0);
                    let problems: Vec<String> = self.info.as_ref().map_or(Vec::new(), |i| i.problems.clone());
                    let songs_missing = problems.iter().any(|p| p.contains("songs folder does not exist") || p.starts_with("No songs"));
                    let videos_wrong = problems.iter().any(|p| p.contains("videos folder"));
                    let settings_damaged = self.info_error.as_ref().is_some_and(|e| e.contains("user.json"));
                    // Some problems come from a setting (a quality an update renamed, a folder): the defaults are a way out.
                    let settings_way_out = self.engine.is_some() && (settings_damaged || !problems.is_empty());
                    ui.horizontal_wrapped(|ui| {
                        if views::button(ui, "Try again").clicked() {
                            let ctx = ui.ctx().clone();
                            self.connect(&ctx);
                        }
                        if settings_way_out
                            && views::button(ui, "Reset the settings")
                                .on_hover_text("Every setting back to the defaults. A damaged settings file is kept beside it as user.damaged-<date>.json.")
                                .clicked()
                        {
                            self.loading = true;
                            self.settings = json!({});
                            self.settings_dirty = Some(std::time::Instant::now());
                            self.save_settings_now();
                        }
                        if self.engine.is_none()
                            && views::button(ui, "Choose the engine folder…").clicked()
                            && let Some(folder) = rfd::FileDialog::new().set_title("The folder with stviz and its Python").pick_folder()
                        {
                            self.engine_folder = Some(folder);
                            let ctx = ui.ctx().clone();
                            self.connect(&ctx);
                        }
                        if songs_missing
                            && views::button(ui, "Choose the songs folder…").clicked()
                            && let Some(folder) = rfd::FileDialog::new().set_title("The folder with the songs").pick_folder()
                        {
                            self.set_setting(&["songs_dir"], json!(folder.display().to_string()));
                        }
                        if videos_wrong
                            && views::button(ui, "Choose the videos folder…").clicked()
                            && let Some(folder) = rfd::FileDialog::new().set_title("Where the videos go").pick_folder()
                        {
                            self.set_setting(&["output_dir"], json!(folder.display().to_string()));
                        }
                        if views::button(ui, "Open log").on_hover_text("The engine's own account, for when the words above are not enough").clicked() {
                            crate::win::open(&crate::cache::data_dir().join("engine.log").to_string_lossy());
                        }
                    });
                });
            });
        });
    }
}
