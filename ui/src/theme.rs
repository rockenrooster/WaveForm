//! Every colour, size and radius in one place (docs/UI_PLAN.md section 5, "Look and feel"), and
//! the egui style built from them.

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Vec2, style::WidgetVisuals};

pub const BG: Color32 = Color32::from_rgb(0x07, 0x0B, 0x14);
pub const PANEL: Color32 = Color32::from_rgb(0x0E, 0x14, 0x22);
pub const RAISED: Color32 = Color32::from_rgb(0x15, 0x1D, 0x30);
// Hover and pressed are meant to be seen at a glance (the owner's rule: clear, high-contrast states).
pub const HOVER: Color32 = Color32::from_rgb(0x26, 0x34, 0x58);
pub const PRESSED: Color32 = Color32::from_rgb(0x33, 0x44, 0x70);
pub const HAIRLINE: Color32 = Color32::from_rgb(0x22, 0x2C, 0x44);
pub const HAIRLINE_HOVER: Color32 = Color32::from_rgb(0x62, 0x73, 0x9E);
pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEC, 0xF6);
pub const QUIET: Color32 = Color32::from_rgb(0x8B, 0x95, 0xAD);
pub const VIOLET: Color32 = Color32::from_rgb(0xD1, 0x6B, 0xF1);
pub const CYAN: Color32 = Color32::from_rgb(0x17, 0xDE, 0xE0);
pub const CAUTION: Color32 = Color32::from_rgb(0xF2, 0xB5, 0x44);
pub const ERROR: Color32 = Color32::from_rgb(0xF2, 0x64, 0x7A);

pub const GRID: f32 = 8.0;
pub const R_PANEL: u8 = 10;
pub const R_CONTROL: u8 = 6;
pub const BODY: f32 = 14.0;
pub const SMALL: f32 = 12.0;
pub const HEADING: f32 = 20.0;
/// The lines of the lyric timing editor.
pub const LYRIC: f32 = 15.0;
/// How long hover and selection take to ease in.
pub const EASE: f32 = 0.12;

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn small() -> FontId {
    FontId::proportional(SMALL)
}

/// Segoe UI Variable (Windows 11), else Segoe UI (Windows 10), else egui's own font.
fn system_font(names: &[&str]) -> Option<Vec<u8>> {
    let dir = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts");
    names.iter().find_map(|name| std::fs::read(dir.join(name)).ok())
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut semibold_family = Vec::new();
    if let Some(bytes) = system_font(&["seguisb.ttf", "SegUIVar.ttf"]) {
        fonts.font_data.insert("semibold".into(), FontData::from_owned(bytes).into());
        semibold_family.push("semibold".to_string());
    }
    if let Some(bytes) = system_font(&["SegUIVar.ttf", "segoeui.ttf"]) {
        fonts.font_data.insert("body".into(), FontData::from_owned(bytes).into());
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "body".into());
    }
    semibold_family.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    fonts.families.insert(FontFamily::Name("semibold".into()), semibold_family);
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, semibold(HEADING)),
            (TextStyle::Body, FontId::proportional(BODY)),
            (TextStyle::Button, FontId::proportional(BODY)),
            (TextStyle::Small, FontId::proportional(SMALL)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        style.spacing.item_spacing = Vec2::new(GRID, GRID);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.interact_size = Vec2::new(40.0, 30.0);
        style.spacing.slider_width = 200.0;
        style.spacing.window_margin = Margin::same(16);
        style.animation_time = EASE;

        let v = &mut style.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = PANEL;
        v.window_fill = RAISED;
        v.window_stroke = Stroke::new(1.0, HAIRLINE);
        v.window_corner_radius = CornerRadius::same(R_PANEL);
        v.window_shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(120) };
        v.popup_shadow = Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(100) };
        v.menu_corner_radius = CornerRadius::same(R_CONTROL);
        v.extreme_bg_color = BG;
        v.faint_bg_color = RAISED;
        v.override_text_color = None;
        v.hyperlink_color = CYAN;
        v.warn_fg_color = CAUTION;
        v.error_fg_color = ERROR;
        v.selection.bg_fill = VIOLET.gamma_multiply(0.45);
        v.selection.stroke = Stroke::new(1.0, VIOLET);
        v.text_cursor.stroke = Stroke::new(2.0, CYAN);

        let control = |fill: Color32, stroke: Color32, text: Color32| WidgetVisuals {
            bg_fill: fill,
            weak_bg_fill: fill,
            bg_stroke: Stroke::new(1.0, stroke),
            corner_radius: CornerRadius::same(R_CONTROL),
            fg_stroke: Stroke::new(1.5, text),
            expansion: 0.0,
        };
        v.widgets.noninteractive = control(PANEL, HAIRLINE, TEXT);
        v.widgets.inactive = control(RAISED, HAIRLINE, TEXT);
        v.widgets.hovered = control(HOVER, HAIRLINE_HOVER, TEXT);
        v.widgets.active = control(PRESSED, VIOLET, TEXT);
        v.widgets.open = control(PRESSED, VIOLET, TEXT);
    });
}

/// A panel's frame: the panel colour, a hairline, the panel radius.
pub fn card() -> egui::Frame {
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, HAIRLINE)).corner_radius(R_PANEL).inner_margin(Margin::same(16))
}

/// The violet-to-cyan accent at `t` (0..1).
pub fn accent_at(t: f32) -> Color32 {
    VIOLET.lerp_to_gamma(CYAN, t.clamp(0.0, 1.0))
}

/// A small letter-spaced capital label: the only all-capitals text in the app (column names).
pub fn column_label(ui: &mut egui::Ui, text: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, egui::TextFormat { font_id: semibold(11.5), color: QUIET, extra_letter_spacing: 1.6, ..Default::default() });
    ui.label(job);
}
