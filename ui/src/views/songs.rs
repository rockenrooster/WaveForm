//! Songs: one row per song (cover, title, a quiet line), search, selection, All / Not made / None.

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::App;
use crate::theme::{self, HAIRLINE, HOVER, PRESSED, QUIET, R_CONTROL, RAISED, TEXT, VIOLET};
use crate::views;

const ROW: f32 = 56.0;

impl App {
    pub fn songs(&mut self, ui: &mut egui::Ui) {
        let Some(info) = self.info.as_ref() else { return };
        ui.horizontal(|ui| {
            theme::column_label(ui, "SONGS");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                views::quiet(ui, info.songs.len().to_string());
            });
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .id(egui::Id::unique("song-search"))
                .hint_text("Search (Ctrl+F)")
                .desired_width(f32::INFINITY)
                .margin(egui::Margin::symmetric(10, 7)),
        );

        let needle = self.search.to_lowercase();
        let rows: Vec<usize> = info.songs.iter().enumerate().filter(|(_, s)| s.title.to_lowercase().contains(&needle)).map(|(i, _)| i).collect();
        let footer = 76.0;
        let list_height = (ui.available_height() - footer).max(ROW * 2.0);
        let mut clicked: Option<(usize, bool)> = None;
        if rows.is_empty() {
            ui.add_space(12.0);
            views::quiet(ui, if info.songs.is_empty() { "No songs in the songs folder.".to_string() } else { format!("No song matches \"{}\".", self.search) });
        }
        egui::ScrollArea::vertical().max_height(list_height).auto_shrink([false, false]).show_rows(ui, ROW, rows.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 4.0; // a row (ROW - 4) and its gap make exactly ROW, as show_rows counts
            for &i in &rows[range] {
                let song = &info.songs[i];
                let selected = self.selected.contains(&song.title);
                let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW - 4.0), Sense::click());
                response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, selected, &song.title));
                let response = response.on_hover_text(match (selected, song.video.is_some()) {
                    (true, true) => "Click to leave this song out (Shift+click for a range). Right-click: play its video",
                    (true, false) => "Click to leave this song out (Shift+click for a range)",
                    (false, true) => "Click to pick this song (Shift+click for a range). Right-click: play its video",
                    (false, false) => "Click to pick this song (Shift+click for a range)",
                });
                if let Some(video) = &song.video {
                    response.context_menu(|ui| {
                        if ui.button("Play").clicked() {
                            crate::win::open(video);
                        }
                        if ui.button("Show in folder").clicked() {
                            crate::win::show_in_folder(video);
                        }
                    });
                }
                let painter = ui.painter();
                let fill = if response.is_pointer_button_down_on() {
                    PRESSED
                } else if response.hovered() {
                    HOVER
                } else if selected {
                    RAISED
                } else {
                    egui::Color32::TRANSPARENT
                };
                painter.rect_filled(rect, R_CONTROL, fill);
                if response.has_focus() {
                    painter.rect_stroke(rect, R_CONTROL, Stroke::new(1.5, VIOLET), StrokeKind::Inside);
                }
                // The tick box.
                let tick = Rect::from_center_size(Pos2::new(rect.left() + 16.0, rect.center().y), Vec2::splat(16.0));
                if selected {
                    painter.rect_filled(tick, 4, TEXT);
                    let (a, b, c) =
                        (tick.left_center() + Vec2::new(3.5, 0.5), tick.center_bottom() + Vec2::new(-1.5, -4.0), tick.right_top() + Vec2::new(-3.5, 4.0));
                    painter.line(vec![a, b, c], Stroke::new(2.0, theme::BG));
                } else {
                    painter.rect_stroke(tick, 4, Stroke::new(1.5, if response.hovered() { QUIET } else { HAIRLINE.gamma_multiply(1.6) }), StrokeKind::Inside);
                }
                // The cover.
                let cover = Rect::from_min_size(Pos2::new(rect.left() + 34.0, rect.center().y - 20.0), Vec2::splat(40.0));
                let waiting = !self.no_cover.contains(&song.title);
                views::picture(ui, cover, self.covers.get(&song.title).map(|p| p.as_path()), "", 6, 0.0, waiting);
                // Title and the quiet line.
                let text_left = cover.right() + 12.0;
                let max_w = rect.right() - text_left - 6.0;
                let painter = ui.painter().with_clip_rect(Rect::from_min_max(Pos2::new(text_left, rect.top()), rect.max).intersect(ui.clip_rect()));
                let body = egui::FontId::proportional(theme::BODY);
                let title = elide_in(ui, &song.title, max_w, body.clone());
                painter.text(Pos2::new(text_left, rect.center().y - 9.0), Align2::LEFT_CENTER, title, body, TEXT);
                let line = match (&song.done, &song.look) {
                    (true, Some(look)) => format!("done · {}", look.words()),
                    (true, None) => "done".to_string(),
                    (false, Some(look)) => format!("not made yet · keeps {}", look.main),
                    (false, None) => "not made yet".to_string(),
                };
                let line = elide(ui, &line, max_w);
                painter.text(Pos2::new(text_left, rect.center().y + 10.0), Align2::LEFT_CENTER, line, theme::small(), QUIET);
                if response.clicked() {
                    clicked = Some((i, ui.input(|inp| inp.modifiers.shift)));
                }
            }
        });
        if let Some((i, shift)) = clicked {
            self.click_song(i, shift, &rows);
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if views::button(ui, "All").on_hover_text("Pick every song shown (Ctrl+A)").clicked() {
                let info = self.info.as_ref();
                self.selected.extend(rows.iter().filter_map(|&i| info.map(|info| info.songs[i].title.clone())));
            }
            if views::button(ui, "Not made").on_hover_text("Pick the songs that have no video yet").clicked()
                && let Some(info) = &self.info
            {
                self.selected = info.songs.iter().filter(|s| !s.done).map(|s| s.title.clone()).collect();
            }
            if views::button(ui, "None").on_hover_text("Leave every song out").clicked() {
                self.selected.clear();
            }
        });
        let n = self.selected.len();
        views::quiet(ui, if n == 1 { "1 selected".to_string() } else { format!("{n} selected") });
    }

    fn click_song(&mut self, index: usize, shift: bool, shown: &[usize]) {
        let Some(info) = &self.info else { return };
        let title = info.songs[index].title.clone();
        let anchor = self.anchor.as_ref().and_then(|a| shown.iter().position(|&i| &info.songs[i].title == a));
        match (shift, anchor, shown.iter().position(|&i| i == index)) {
            (true, Some(a), Some(b)) => {
                let (lo, hi) = (a.min(b), a.max(b));
                // The range takes the state the anchor row was left in.
                let pick = self.selected.contains(&info.songs[shown[a]].title);
                for &i in &shown[lo..=hi] {
                    if pick {
                        self.selected.insert(info.songs[i].title.clone());
                    } else {
                        self.selected.remove(&info.songs[i].title);
                    }
                }
            }
            _ => {
                if !self.selected.remove(&title) {
                    self.selected.insert(title.clone());
                }
            }
        }
        self.anchor = Some(title);
    }
}

/// Cuts `text` with an ellipsis to fit `width` at the small size.
pub fn elide(ui: &egui::Ui, text: &str, width: f32) -> String {
    elide_in(ui, text, width, theme::small())
}

/// Cuts `text` with an ellipsis to fit `width` in `font`.
pub fn elide_in(ui: &egui::Ui, text: &str, width: f32, font: egui::FontId) -> String {
    let fits = |t: &str| ui.fonts_mut(|f| f.layout_no_wrap(t.to_string(), font.clone(), TEXT).size().x) <= width;
    if fits(text) {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>() + "…";
        if fits(&candidate) {
            return candidate;
        }
    }
    String::new()
}
