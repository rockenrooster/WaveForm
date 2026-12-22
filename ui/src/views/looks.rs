//! Look: Fits each song / Default / Pick, the gallery of visuals rendered on the first selected song,
//! and the chosen look large at three moments. Pictures come from the engine's still lane, one at
//! a time, and are kept on disk (cache.rs), so a second visit is instant.

use std::collections::HashSet;
use std::path::PathBuf;

use eframe::egui::{self, Rect, Vec2};
use serde_json::json;

use crate::engine::{StillItem, Variation};
use crate::model::Visual;
use crate::theme::{self, QUIET, R_PANEL};
use crate::views;
use crate::{App, LookMode, Moment};

impl App {
    pub fn looks(&mut self, ui: &mut egui::Ui) {
        let Some(info) = self.info.clone() else { return };
        theme::column_label(ui, "LOOK");
        let options = [
            (LookMode::Fits, "Fits each song", "The engine picks the world that suits each song's mood"),
            (LookMode::Default, "Default", "The channel look, in the version set in Settings"),
            (LookMode::Pick, "Pick", "One look for every song selected"),
        ];
        views::segmented(ui, &mut self.mode, &options, true);
        ui.add_space(4.0);

        // While the Colours sheet is open, its song (it can go to another one there).
        let song = self.shown_song().cloned();
        if let Some(song) = &song {
            self.still_song = Some(song.title.clone());
        }
        let no_selection = self.selected.is_empty();
        let default = self.default_look(&info);
        // The gallery in the owner's order: their favourites first, the ones they put away at the end under a line of their own (Pick), or
        // not at all (Fits each song: the engine does not choose those).
        let (favourites, hidden) = (self.looks_marked("favourites"), self.looks_marked("hidden"));
        let away = |v: &&Visual| hidden.contains(&v.id);
        let mut shown: Vec<&Visual> = match self.mode {
            LookMode::Default => channel_looks(&info),
            // What "Fits each song" can choose from: not the retired ones, nor new ones not approved yet ("pick").
            LookMode::Fits => info.visuals.iter().filter(|v| v.kind != "legacy" && v.kind != "pick" && !away(v)).collect(),
            LookMode::Pick => info.visuals.iter().collect(),
        };
        if self.mode != LookMode::Default {
            shown.sort_by_key(|v| (hidden.contains(&v.id), v.kind == "legacy", !favourites.contains(&v.id))); // (stable: the engine's order within)
        }
        let put_away = if self.mode == LookMode::Pick { shown.iter().filter(|v| away(v)).count() } else { 0 };
        let see_hidden_id = egui::Id::unique("looks put away shown");
        let see_hidden = ui.data(|d| d.get_temp::<bool>(see_hidden_id)).unwrap_or(false);
        if put_away > 0 && !see_hidden {
            shown.retain(|v| !away(v));
        }
        if self.mode == LookMode::Pick && !shown.iter().any(|v| v.id == self.picked) {
            self.picked = shown.first().map(|v| v.id.clone()).unwrap_or_default();
        }
        let chosen: Option<String> = match self.mode {
            LookMode::Pick => Some(self.picked.clone()),
            LookMode::Default => Some(default.clone()),
            LookMode::Fits => song.as_ref().and_then(|s| s.look.as_ref()).map(|l| l.main.clone()).filter(|m| info.visuals.iter().any(|v| &v.id == m)),
        };

        // Ask for what is missing: the large picture first, then the tiles, then the other moments. Also while a render
        // runs (the next song of the queue is set up meanwhile; a picture takes the GPU for a second or two), but not
        // while a settings change is on its way to user.json (the engine would draw the old one under the new one's
        // name); the ones on disk show anyway.
        let ask = self.settings_settled();
        if let Some(song) = &song {
            let mut wanted: Vec<(String, Moment)> = Vec::new();
            if self.colors.open {
                // Only the picture the Colours sheet shows: each change of colour is a new set of pictures.
                wanted.push((self.colors_look(&info, song), self.moment));
            } else {
                if let Some(id) = &chosen {
                    wanted.push((id.clone(), self.moment));
                }
                wanted.extend(shown.iter().map(|v| (v.id.clone(), Moment::Drop)));
                if let Some(id) = &chosen {
                    wanted.extend([Moment::Calm, Moment::Groove, Moment::Drop].into_iter().map(|m| (id.clone(), m)));
                }
            }
            self.want_stills(ui.ctx(), song, &wanted, ask);
        }

        let hint = match (self.mode, no_selection) {
            (_, true) => "No song selected: the pictures are of the last one shown.",
            (LookMode::Fits, _) => "Each song gets the world that suits its mood. Songs with a saved look keep it.",
            (LookMode::Default, _) => "The channel look. Click a version to make it the default.",
            (LookMode::Pick, _) => "Every song selected gets the look picked here. Point at one to star it or put it away.",
        };
        views::quiet(ui, hint);
        // Default puts a logo in the middle: say whose, and where to change it.
        if self.mode == LookMode::Default {
            let badge = self.get_str(&["look", "badge"], "");
            let name = std::path::Path::new(&badge).file_name().map_or(String::new(), |n| n.to_string_lossy().to_string());
            ui.horizontal(|ui| {
                views::quiet(ui, "Logo in the middle:");
                ui.label(egui::RichText::new(if badge.is_empty() { "WaveForm's badge".to_string() } else { name }).font(theme::small()).color(theme::TEXT));
                if views::button(ui, "Change in Settings…").on_hover_text("Use your own logo, such as your channel's").clicked() {
                    self.close_drops(); // its clip stops, and its list is saved now
                    self.close_lyrics();
                    self.close_colors();
                    self.settings_open = true;
                }
            });
        }
        self.song_switches(ui);
        ui.add_space(4.0);

        // The ring round the cover, for a look picked here that has a choice of them (its scene's "rings").
        let rings: Vec<String> = chosen
            .as_ref()
            .filter(|_| self.mode != LookMode::Fits && self.settings.pointer("/look/circle") != Some(&serde_json::Value::Bool(false)))
            .and_then(|id| info.visuals.iter().find(|v| &v.id == id))
            .map(|v| v.rings.clone())
            .filter(|r| r.len() > 1)
            .unwrap_or_default();

        // The large picture takes what is left under the gallery, at 16:9, at most the width.
        let width = ui.available_width();
        let large_h = (width * 9.0 / 16.0).min(ui.available_height() * 0.46).max(120.0);
        let ring_h = if rings.is_empty() { 0.0 } else { RING_ROW_H };
        let gallery_h = (ui.available_height() - large_h - 52.0 - ring_h).max(110.0);
        let dim = if self.mode == LookMode::Fits || no_selection { 0.55 } else { 0.0 };
        // Keep Default's versions in one row even in the smallest window, and four looks to a row there.
        let cell_width = if self.mode == LookMode::Default || width < 520.0 { 118.0 } else { 128.0 };
        let columns = ((width + 8.0) / cell_width).floor().max(2.0) as usize;
        let tile_w = ((width - 8.0 * (columns as f32 - 1.0) - 14.0) / columns as f32).floor();
        let mut picked_now: Option<String> = None;
        let mut marked: Option<(&str, String)> = None;
        let mut see_hidden_now = see_hidden;
        egui::ScrollArea::vertical().id_salt("gallery").max_height(gallery_h).auto_shrink([false, true]).show(ui, |ui| {
            let of = |legacy: bool, hidden: bool| -> Vec<&Visual> {
                shown.iter().copied().filter(|v| (away(v) && put_away > 0) == hidden && (hidden || (v.kind == "legacy") == legacy)).collect()
            };
            let heading = |ui: &mut egui::Ui, words: &str| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    views::quiet(ui, words);
                    let rect = ui.available_rect_before_wrap();
                    ui.painter().hline(rect.x_range(), rect.center().y, egui::Stroke::new(1.0, theme::HAIRLINE));
                });
            };
            for (words, group) in [("", of(false, false)), ("Legacy", of(true, false)), ("Put away", of(false, true))] {
                if words == "Put away" && put_away > 0 {
                    // One line for them, whether they show or not: the way back.
                    ui.add_space(4.0);
                    let count = if put_away == 1 { "1 look put away".to_string() } else { format!("{put_away} looks put away") };
                    ui.horizontal(|ui| {
                        views::quiet(ui, count);
                        if views::button(ui, if see_hidden { "Close" } else { "Show" }).clicked() {
                            see_hidden_now = !see_hidden;
                        }
                    });
                } else if !words.is_empty() && !group.is_empty() {
                    heading(ui, words);
                }
                for row in group.chunks(columns) {
                    ui.horizontal(|ui| {
                        for visual in row {
                            let path = song.as_ref().map(|s| self.still(s, &visual.id, Moment::Drop));
                            let ready = path.as_ref().filter(|p| self.ready.contains(*p));
                            let selected = match self.mode {
                                LookMode::Pick => visual.id == self.picked,
                                LookMode::Default => visual.id == default,
                                LookMode::Fits => false,
                            };
                            let enabled = self.mode != LookMode::Fits;
                            let name = if visual.id == default {
                                format!("{} (default)", visual.title)
                            } else if visual.kind == "pick" {
                                format!("{} (new)", visual.title)
                            } else {
                                visual.title.clone()
                            };
                            let failed = path.as_ref().is_some_and(|p| self.failed.contains(p));
                            let waiting = song.is_some() && !failed; // no song: no picture is coming
                            let (starred, gone) = (favourites.contains(&visual.id), hidden.contains(&visual.id));
                            let dim = if gone { 0.55 } else { dim };
                            let response = views::tile(ui, tile_w, ready.map(|p| p.as_path()), &name, selected, dim, enabled, waiting);
                            // The star and the way out, on the picture's corner: on the tile pointed at (or with the keyboard on one of
                            // them), the star of a favourite always.
                            if self.mode != LookMode::Default {
                                let corner = egui::pos2(response.rect.right() - 15.0, response.rect.top() + 15.0);
                                let (star_id, away_id) = (response.id.with("star"), response.id.with("away"));
                                let near = ui.rect_contains_pointer(response.rect) || ui.memory(|m| m.has_focus(star_id) || m.has_focus(away_id));
                                if near {
                                    let tip = if starred { "A favourite: shown first. Click to take the star back" } else { "Make it a favourite: it is shown first" };
                                    let star = views::corner_button(ui, star_id, corner, &format!("Favourite: {}", visual.title), starred, |p, c, color| {
                                        views::star(p, c, 7.0, color, starred)
                                    });
                                    if star.on_hover_text(tip).clicked() {
                                        marked = Some(("favourites", visual.id.clone()));
                                    }
                                    let tip = if gone { "Bring it back" } else { "Put it away: not shown here, and not chosen by \"Fits each song\"" };
                                    let out = views::corner_button(ui, away_id, corner - Vec2::new(26.0, 0.0), &format!("Put away: {}", visual.title), gone, |p, c, color| {
                                        let line = egui::Stroke::new(1.6, color);
                                        p.hline(c.x - 5.0..=c.x + 5.0, c.y, line);
                                        if gone {
                                            p.vline(c.x, c.y - 5.0..=c.y + 5.0, line); // + : back
                                        }
                                    });
                                    if out.on_hover_text(tip).clicked() {
                                        marked = Some(("hidden", visual.id.clone()));
                                    }
                                } else if starred {
                                    ui.painter().circle_filled(corner, 9.0, theme::BG.gamma_multiply(0.7));
                                    views::star(ui.painter(), corner, 6.0, theme::TEXT, true);
                                }
                            }
                            let response =
                                if failed { response.on_hover_text("This picture could not be made") } else { response.on_hover_text(&visual.title) };
                            if response.clicked() {
                                picked_now = Some(visual.id.clone());
                            }
                        }
                    });
                }
            }
        });
        if see_hidden_now != see_hidden {
            ui.data_mut(|d| d.insert_temp(see_hidden_id, see_hidden_now));
        }
        if let Some((list, id)) = marked {
            self.mark_look(list, &id);
        }
        if let Some(id) = picked_now {
            match self.mode {
                LookMode::Pick => self.picked = id,
                LookMode::Default if id != default => self.set_setting(&["look", "default"], json!(id)),
                _ => {}
            }
        }

        // The large picture and its moment.
        ui.add_space(6.0);
        let mut shuffle = None;
        ui.horizontal(|ui| {
            let title = match &chosen {
                Some(id) => {
                    let name = info.visuals.iter().find(|v| &v.id == id).map_or(id.clone(), |v| v.title.clone());
                    format!("{name}{}", song.as_ref().map_or(String::new(), |s| format!(" on {}", s.title)))
                }
                None => "Picked for each song when it is made".to_string(),
            };
            // Shuffle, another variation of the look for this song: not where the engine picks the look, or keeps the song's.
            let varies = song.as_ref().zip(chosen.as_ref()).filter(|_| self.mode != LookMode::Fits);
            let earlier = varies.is_some_and(|(s, id)| self.variations.contains_key(&variation_key(&s.title, id)));
            // A long song title is cut here, not the buttons and the moments beside it.
            let room = ui.available_width()
                - if chosen.is_some() { 220.0 } else { 0.0 }
                - if varies.is_some() { 74.0 } else { 0.0 }
                - if earlier { 56.0 } else { 0.0 };
            ui.allocate_ui_with_layout(egui::Vec2::new(room.max(60.0), 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(egui::RichText::new(&title).color(theme::TEXT)).truncate()).on_hover_text(&title);
            });
            // The moments only mean something when there is a picture to show them in.
            if chosen.is_some() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.allocate_ui_with_layout(egui::vec2(210.0, 32.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        views::segmented(
                            ui,
                            &mut self.moment,
                            &[
                                (Moment::Calm, "calm", "A quiet part"),
                                (Moment::Groove, "groove", "A busy part"),
                                (Moment::Drop, "drop", "Just after the first drop"),
                            ],
                            true,
                        );
                    });
                    if varies.is_some() {
                        let tip = "Another variation of this look for this song. Its video is made with the one shown here (some looks vary only a little)";
                        if views::button(ui, "Shuffle").on_hover_text(tip).clicked() {
                            shuffle = Some(true);
                        }
                        if earlier && views::button(ui, "Back").on_hover_text("The variation before this one").clicked() {
                            shuffle = Some(false);
                        }
                    }
                });
            }
        });
        if let (Some(on), Some(song), Some(id)) = (shuffle, &song, &chosen) {
            if on { self.shuffle(&song.title, id) } else { self.shuffle_back(&song.title, id) }
        }
        if let Some(id) = chosen.as_ref().filter(|_| !rings.is_empty()) {
            self.ring_row(ui, id, &rings);
        }
        let rect = ui.available_rect_before_wrap();
        let h = rect.height().min(rect.width() * 9.0 / 16.0);
        let pic = Rect::from_min_size(rect.min + Vec2::new((rect.width() - h * 16.0 / 9.0) / 2.0, 0.0), Vec2::new(h * 16.0 / 9.0, h));
        ui.allocate_rect(pic, egui::Sense::hover());
        match (&song, &chosen) {
            (Some(s), Some(id)) => {
                let path = self.still(s, id, self.moment);
                let ready = self.ready.contains(&path).then_some(path.as_path());
                let failed = self.failed.contains(&path);
                let label = if failed { "This picture could not be made" } else { "Making the picture" };
                self.live_picture(ui, pic, s, id, ready, label, if no_selection { 0.4 } else { 0.0 }, !failed);
            }
            _ => {
                self.live.close();
                ui.painter().rect_filled(pic, R_PANEL, theme::RAISED);
                let text = if song.is_none() { "Pick a song to see the looks on it" } else { "The engine picks the world for each song when it is made" };
                ui.painter().text(pic.center(), egui::Align2::CENTER_CENTER, text, theme::small(), QUIET);
            }
        }
    }

    /// Which variation of look `visual` this song's picture shows, and its video is made with: the one the song keeps, where
    /// its look is kept (Fits each song), else the one Shuffle was left at, else the song's own first one.
    pub fn variation(&self, song: &crate::model::Song, visual: &str) -> Variation {
        let scale = self.info.as_ref().map_or(serde_json::Value::Null, |i| i.mood_scale.clone());
        if self.mode == LookMode::Fits
            && let Some(look) = song.look.as_ref().filter(|l| l.main == visual)
            && let Some(seed) = look.seed
        {
            return Variation { seed, ring: look.circle.clone(), palette: look.palette.clone(), mood: look.mood, scale };
        }
        let picked = self.variations.get(&variation_key(&song.title, visual)).and_then(|seeds| seeds.last().copied());
        Variation { seed: picked.unwrap_or_else(|| first_seed(&song.title, visual)), scale, ..Default::default() }
    }

    /// Shuffle: another variation of the look for this song, clearly another one. Back takes it back.
    fn shuffle(&mut self, title: &str, look: &str) {
        let seeds = self.variations.entry(variation_key(title, look)).or_default();
        let now = seeds.last().copied().unwrap_or_else(|| first_seed(title, look));
        seeds.push(next_seed(title, look, now));
        if seeds.len() > 40 {
            seeds.remove(0); // far enough to go back
        }
    }

    fn shuffle_back(&mut self, title: &str, look: &str) {
        let key = variation_key(title, look);
        if let Some(seeds) = self.variations.get_mut(&key) {
            seeds.pop();
            if seeds.is_empty() {
                self.variations.remove(&key);
            }
        }
    }

    /// The ring round the cover for look `id`, which can have any of `rings`: Auto (the one that suits each song's
    /// energy, the engine's looks.ring_for: the same in the picture and the video) or one of them, for every video and picture
    /// of that look (Settings' look.rings; a song in the queue keeps the choice it was added with).
    fn ring_row(&mut self, ui: &mut egui::Ui, id: &str, rings: &[String]) {
        let set = self.settings.pointer(&format!("/look/rings/{id}")).and_then(serde_json::Value::as_str);
        let mut value = set.and_then(|s| rings.iter().position(|r| r == s)).map_or(0, |i| i + 1);
        let labels: Vec<String> = rings.iter().map(|r| ring_label(r)).collect();
        let mut options: Vec<(usize, &str, &str)> = vec![(0, "Auto", "The ring that suits each song's energy: the picture shows the one its video gets")];
        options.extend(labels.iter().enumerate().map(|(i, label)| (i + 1, label.as_str(), "This ring in every video of this look")));
        let mut changed = false;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Ring").color(theme::TEXT)).on_hover_text("The ring round the cover in this look");
            changed = views::segmented(ui, &mut value, &options, true);
        });
        if changed {
            let mut table = self.settings.pointer("/look/rings").and_then(serde_json::Value::as_object).cloned().unwrap_or_default();
            match value.checked_sub(1).and_then(|i| rings.get(i)) {
                Some(style) => table.insert(id.to_string(), json!(style)),
                None => table.remove(id),
            };
            self.set_setting(&["look", "rings"], serde_json::Value::Object(table));
        }
    }

    /// The looks on one of the owner's lists (Settings' look.favourites, look.hidden).
    fn looks_marked(&self, list: &str) -> Vec<String> {
        let held = self.settings.pointer(&format!("/look/{list}")).and_then(serde_json::Value::as_array);
        held.into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect()
    }

    /// Puts a look on one of the lists, or takes it off. A favourite is not put away, and one put away is no favourite.
    fn mark_look(&mut self, list: &str, id: &str) {
        let mut held = self.looks_marked(list);
        let on = !held.iter().any(|v| v == id);
        held.retain(|v| v != id);
        if on {
            held.push(id.to_string());
            let other = if list == "hidden" { "favourites" } else { "hidden" };
            let mut rest = self.looks_marked(other);
            if rest.iter().any(|v| v == id) {
                rest.retain(|v| v != id);
                self.set_setting(&["look", other], json!(rest));
            }
        }
        self.set_setting(&["look", list], json!(held));
    }

    /// The version "Default" means: the one just chosen here, before the engine has answered.
    pub fn default_look(&self, info: &crate::model::Info) -> String {
        self.settings.pointer("/look/default").and_then(|v| v.as_str()).unwrap_or(&info.default).to_string()
    }

    /// The song shown: its drops and its lyrics, each on or off at a click, and the way to their editors. Both are the
    /// song's own (user.json), whatever the look.
    fn song_switches(&mut self, ui: &mut egui::Ui) {
        let Some(song) = self.picture_song().cloned() else { return };
        // "Drops in this song" is off when its list is empty (the engine reads [] as "no drops").
        let drops_on = self.switch_shown(&song.title, "drops", song.drops.as_ref().and_then(serde_json::Value::as_array).is_none_or(|list| !list.is_empty()));
        ui.add_space(2.0);
        // The title takes what the rest of the row (its width a frame ago) leaves of the column. The row was wider than the
        // smallest window's column, which then ran out under the next one, its right edge cut off.
        let width = ui.available_width();
        let gap = if width < 520.0 { 6.0 } else { 14.0 };
        let rest_id = egui::Id::unique("the switches beside the song's title");
        let rest = ui.data(|d| d.get_temp::<f32>(rest_id)).unwrap_or(430.0);
        let row = ui.horizontal(|ui| {
            let title = ui.allocate_ui_with_layout(egui::vec2((width - rest).clamp(40.0, 150.0), 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(egui::RichText::new(&song.title).font(theme::small()).color(QUIET)).truncate())
                    .on_hover_text(format!("{}: its drops and lyrics", song.title));
            });
            let mut on = drops_on;
            if views::toggle(ui, &mut on, "Drops").on_hover_text("The ring and the flash on its drops. Off: none in this song").changed() {
                self.song_switch.insert((song.title.clone(), "drops"), (on, std::time::Instant::now()));
                self.quick_drops(&song.title, song.drops.as_ref(), on);
            }
            ui.label(egui::RichText::new("Drops").color(theme::TEXT));
            // The finder's drops, never checked by ear: it gets about one in ten wrong (waveform-engine dev drop-score).
            let unchecked = drops_on && self.drops_unchecked(&song);
            let edit = views::button(ui, "Edit…");
            if unchecked {
                views::alert_mark(ui, edit.rect);
            }
            let tip = if unchecked {
                "Not checked by ear: these are the drop finder's, and it gets about one drop in ten wrong. Listen to them here, and keep them or move them"
            } else {
                "Place this song's drops on its timeline"
            };
            if edit.on_hover_text(tip).clicked() {
                self.close_lyrics();
                self.open_drops();
            }
            ui.add_space(gap);
            let has = song.lyrics.is_some();
            let mut lyrics_on = has && self.switch_shown(&song.title, "lyrics", song.lyrics_on);
            let toggle = ui.add_enabled_ui(has, |ui| views::toggle(ui, &mut lyrics_on, "Lyrics")).inner;
            let toggle = toggle
                .on_hover_text(if song.lyrics.as_deref() == Some("timed") {
                    "Its lyrics, timed to the singing, at the bottom of the video"
                } else {
                    "Its lyrics at the bottom of the video: they are timed to the singing when it is made"
                })
                .on_disabled_hover_text("No lyrics in this song's file: add them with Edit…");
            if toggle.changed()
                && let Some(engine) = &self.engine
            {
                self.song_switch.insert((song.title.clone(), "lyrics"), (lyrics_on, std::time::Instant::now()));
                engine.lyrics(&song.title, serde_json::json!({"on": lyrics_on}));
            }
            ui.label(egui::RichText::new("Lyrics").color(if has { theme::TEXT } else { QUIET }));
            // Lines whose timing the listening doubts (unheard, odd, moved): the timing editor marks them.
            let doubted = lyrics_on && (song.lyrics_checks > 0 || song.lyrics_unmarked);
            let edit = views::button(ui, "Edit…");
            if doubted {
                views::alert_mark(ui, edit.rect);
            }
            let tip = match song.lyrics_checks {
                _ if !doubted => "This song's lyrics: from its file, pasted, or an LRC file".to_string(),
                0 => "Timed by listening before doubtful lines were marked: Time them again to see which lines need a look (making the video does it too), or listen through them in Check the timing… and press They're right".to_string(),
                1 => "1 line's timing is doubtful: Check the timing… marks it".to_string(),
                n => format!("{n} lines' timing is doubtful: Check the timing… marks them"),
            };
            if edit.on_hover_text(tip).clicked() {
                self.open_lyrics();
            }
            ui.add_space(gap);
            // No switch: a song always has colours, its own or each look's, and reacts as Settings say or its own way.
            // "Colors…" until it also held the cover's size and the vignette (2026-12-15).
            let own = crate::colors::Own::from_value(song.colors.as_ref());
            let (recolored, reacts, frames) = (own.recolors(), own.react.iter().any(Option::is_some), own.frames());
            let label = egui::RichText::new("Appearance…").color(if recolored || reacts || frames { theme::CYAN } else { theme::TEXT });
            let tip = if recolored || reacts || frames {
                let mine: Vec<&str> = [(recolored, "colors"), (frames, "cover size, cover brightness or vignette"), (reacts, "way of reacting")]
                    .into_iter()
                    .filter_map(|(on, what)| on.then_some(what))
                    .collect();
                format!("This song has its own {}, in every look it is made with: change them", mine.join(", "))
            } else {
                "This song's colors, what is in its middle, how much of its cover shows and how bright, its vignette and how its picture reacts".to_string()
            };
            if ui.add(egui::Button::new(label)).on_hover_text(tip).clicked() {
                self.open_colors();
            }
            title.response.rect.right()
        });
        ui.data_mut(|d| d.insert_temp(rest_id, row.response.rect.right() - row.inner));
    }

    /// A switch as just flipped, until the song list says the same (or 6 s have passed: the save failed, and the list
    /// is the truth). It flipped back for a second or two before, and a second click then undid the first.
    fn switch_shown(&self, title: &str, which: &'static str, listed: bool) -> bool {
        match self.song_switch.get(&(title.to_string(), which)) {
            Some((on, at)) if *on != listed && at.elapsed() < std::time::Duration::from_secs(6) => *on,
            _ => listed,
        }
    }

    /// A new song list came: the switches it agrees with are no longer held.
    pub fn switches_listed(&mut self) {
        let Some(info) = &self.info else { return };
        self.song_switch.retain(|(title, which), (on, _)| {
            info.songs.iter().find(|s| &s.title == title).is_some_and(|s| {
                let listed = if *which == "drops" {
                    s.drops.as_ref().and_then(serde_json::Value::as_array).is_none_or(|list| !list.is_empty())
                } else {
                    s.lyrics_on
                };
                listed != *on
            })
        });
    }

    /// Drops on or off for one song from the Look column. Off saves an empty list; on brings back the list it had when
    /// it was switched off here, or lets config.toml's or the finder's apply again.
    fn quick_drops(&mut self, title: &str, list: Option<&serde_json::Value>, on: bool) {
        let Some(engine) = &self.engine else { return };
        if on {
            // The list, and the snapshot of the finder's drops it kept (so the picture comes back as it was).
            let back = self.drops_kept.remove(title);
            let list = back.as_ref().and_then(|v| v.get("list")).and_then(|v| v.as_array().cloned());
            let kept = back.as_ref().and_then(|v| v.get("kept")).and_then(|v| v.as_array().cloned()).unwrap_or_default();
            engine.save_drops(title, list, kept, None);
        } else {
            if let Some(list) = list.filter(|v| v.as_array().is_some_and(|a| !a.is_empty())) {
                let kept = self.info.as_ref().and_then(|i| i.songs.iter().find(|s| s.title == title)).and_then(|s| s.kept.clone());
                self.drops_kept.insert(title.to_string(), serde_json::json!({"list": list, "kept": kept}));
            }
            engine.save_drops(title, Some(Vec::new()), Vec::new(), None);
        }
        if self.drops.song.as_deref() == Some(title) {
            // The Drops sheet reads the song again when it opens.
            self.drops.song = None;
            self.drops.timeline = None;
        }
    }

    pub fn still(&self, song: &crate::model::Song, visual: &str, moment: Moment) -> PathBuf {
        let root = self.engine.as_ref().map(|e| e.location.root.clone()).unwrap_or_default();
        let setting = |path: &str| self.settings.pointer(path).map_or(String::new(), |v| v.to_string());
        let with = self.variation(song, visual);
        let look = format!(
            "{:.4}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            with.seed, // which variation of the look, and the ring and colours of one the song keeps
            with.ring.as_deref().unwrap_or(""),
            with.palette.as_deref().unwrap_or(""),
            with.mood.map_or_else(|| with.scale.to_string(), |m| format!("{m:?}")), // how big its kicks are, and the ring that suits it
            setting("/look/emblem_colors"),
            setting("/look/badge"), // the Default looks' badge
            setting("/look/badge_recolor"), // a badge in each look's colours, or its own
            setting("/look/cover_recolor"), // the cover in the middle in each look's colours, or as it is
            setting("/look/circle"),
            setting(&format!("/look/rings/{visual}")), // the ring chosen for this look: its pictures only
            setting("/timing/drops"),
            setting("/react"), // camera, kick brightness and drop flash change the picture too
            song.drops.as_ref().map_or(String::new(), |d| d.to_string()),
            song.kept.as_ref().map_or(String::new(), |d| d.to_string()), // the finder's drops it keeps as found
            // The song's own colours: the Colours sheet's while they are set there.
            crate::colors::Own::key(self.colors_for(song).as_ref()),
            // The Default looks show the song's timed lyrics: their timing, the style, and the switches.
            if song.lyrics_stamp > 0.0 && song.lyrics_on {
                format!(
                    "{}|{}|{}|{}|{}",
                    song.lyrics_stamp,
                    setting("/look/lyrics"),
                    setting("/look/lyrics_style"),
                    setting("/look/lyrics_room"),
                    song.lyrics_style.as_deref().unwrap_or("")
                )
            } else {
                String::new()
            }
        );
        crate::cache::still_path(&root, &song.title, &song.file, visual, moment.word(), &look)
    }

    /// The pictures wanted now: the ones on disk are shown, the others are queued (when `ask`: not
    /// while a settings change is unsaved). Pictures no longer wanted, of another song or under a key a setting or
    /// the song's drops changed, leave memory and the queue: each is about 2 MB of RAM and of video memory.
    fn want_stills(&mut self, ctx: &egui::Context, song: &crate::model::Song, wanted: &[(String, Moment)], ask: bool) {
        let wanted: Vec<(String, Moment, PathBuf)> = wanted.iter().map(|(v, m)| (v.clone(), *m, self.still(song, v, *m))).collect();
        let keep: HashSet<PathBuf> = wanted.iter().map(|w| w.2.clone()).collect();
        if self.lane_song.as_deref() != Some(song.title.as_str()) {
            // Pictures queued for another song will not come; they may be asked for again later.
            self.pending.clear();
            self.failed.clear();
            self.absent.clear();
            self.lane_song = Some(song.title.clone());
            if let Some(engine) = &self.engine {
                engine.stills(&song.file, Vec::new());
            }
        }
        for path in self.ready.iter().filter(|p| !keep.contains(*p)) {
            ctx.forget_image(&views::file_uri(path));
        }
        self.ready.retain(|p| keep.contains(p));
        self.pending.retain(|p| keep.contains(p));
        let mut items: Vec<StillItem> = Vec::new();
        for (visual, moment, out) in wanted {
            let known = self.ready.contains(&out) || self.pending.contains(&out) || self.failed.contains(&out) || self.absent.contains(&out);
            if known || items.iter().any(|i| i.out == out) {
                continue;
            }
            if out.is_file() {
                self.ready.insert(out);
            } else if ask {
                let with = self.variation(song, &visual);
                items.push(StillItem { look: visual, at: moment.word().to_string(), out, colors: self.colors_for(song), with });
            } else {
                self.absent.insert(out); // looked for once; asked for when asking is possible again
            }
        }
        let Some(engine) = &self.engine else { return };
        if !ask {
            return;
        }
        engine.keep_stills(&keep);
        for item in &items {
            self.pending.insert(item.out.clone());
        }
        if !items.is_empty() {
            engine.stills(&song.file, items);
        }
    }
}

/// Where App::variations keeps a song's variations of a look.
fn variation_key(title: &str, look: &str) -> String {
    format!("{title}|{look}")
}

/// A variation as the engine takes it: 0..1, four decimals (looks.Look's seed), always the same for the same text.
fn seed_of(text: &str) -> f64 {
    (crate::cache::fnv(text) % 10_000) as f64 / 10_000.0
}

/// The variation of a look a song starts with: its own, so that songs made with one look do not all come out alike, and
/// the same every time, so that the picture is the video.
fn first_seed(title: &str, look: &str) -> f64 {
    seed_of(&variation_key(title, look))
}

/// The one Shuffle goes to from `now`: at least a tenth away, as near ones look alike.
fn next_seed(title: &str, look: &str, now: f64) -> f64 {
    (0..1000).map(|k| seed_of(&format!("{title}|{look}|{now:.4}|{k}"))).find(|x| (x - now).abs() >= 0.1).unwrap_or(0.5)
}

/// The Ring row's height with the space above it, taken from the gallery so the large picture keeps its size.
const RING_ROW_H: f32 = 36.0;

/// A ring style's name in the Ring row: "spikes" is Spikes.
fn ring_label(style: &str) -> String {
    let mut chars = style.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

/// The channel look's versions in a fixed order (the first version, "emblem", is v1): choosing
/// another default must not move the tiles under the pointer.
pub fn channel_looks(info: &crate::model::Info) -> Vec<&Visual> {
    let mut looks: Vec<&Visual> = info.visuals.iter().filter(|v| v.kind == "default" || v.kind == "channel").collect();
    looks.sort_by_key(|v| if v.id == "emblem" { String::new() } else { v.id.clone() });
    looks
}

#[cfg(test)]
mod tests {
    use crate::App;

    #[test]
    fn a_look_is_a_favourite_or_put_away_not_both() {
        let mut app = App::for_test();
        app.mark_look("favourites", "ocean");
        app.mark_look("favourites", "nebula");
        assert_eq!((app.looks_marked("favourites"), app.looks_marked("hidden").len()), (vec!["ocean".to_string(), "nebula".to_string()], 0));
        app.mark_look("hidden", "ocean");
        assert_eq!((app.looks_marked("favourites"), app.looks_marked("hidden")), (vec!["nebula".to_string()], vec!["ocean".to_string()]));
        app.mark_look("hidden", "ocean");
        assert!(app.looks_marked("hidden").is_empty(), "a second time brings it back");
    }
}
