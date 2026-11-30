use egui::{Color32, CornerRadius, Stroke, Visuals};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemePreference {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind {
    Dark,
    Light,
}

#[derive(Clone, Debug)]
pub struct Tokens {
    pub bg_window: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub input_bg: Color32,
    pub surface_hover: Color32,
    pub row_even: Color32,
    pub row_odd: Color32,
    pub row_selected: Color32,
    pub tbl_hdr_bg: Color32,
    pub accent_blue: Color32,
    pub success_green: Color32,
    pub warning_amber: Color32,
    pub error_rose: Color32,
    pub text_main: Color32,
    pub text_muted: Color32,
    pub text_dim: Color32,
    pub val_changed: Color32,

    pub badge_mod_bg: Color32,
    pub badge_mod_border: Color32,
    pub badge_mod_fg: Color32,

    pub badge_add_bg: Color32,
    pub badge_add_border: Color32,
    pub badge_add_fg: Color32,

    pub badge_rem_bg: Color32,
    pub badge_rem_border: Color32,
    pub badge_rem_fg: Color32,

    pub btn_export_bg: Color32,

    pub title_bg: Color32,
    pub val_changed_bg: Color32,
    pub val_changed_border: Color32,
    pub btn_nav_bg: Color32,
    pub btn_nav_border: Color32,
    pub btn_nav_fg: Color32,
}

impl Tokens {
    pub fn dark() -> Self {
        Self {
            bg_window: Color32::from_rgb(0x0a, 0x0e, 0x17),
            card_bg: Color32::from_rgb(0x11, 0x18, 0x27),
            card_border: Color32::from_rgb(0x1f, 0x29, 0x37),
            input_bg: Color32::from_rgb(0x0d, 0x13, 0x1f),
            surface_hover: Color32::from_rgb(0x1f, 0x29, 0x37),
            row_even: Color32::from_rgb(0x11, 0x18, 0x27),
            row_odd: Color32::from_rgb(0x0e, 0x15, 0x22),
            row_selected: Color32::from_rgb(0x1e, 0x29, 0x3b),
            tbl_hdr_bg: Color32::from_rgb(0x17, 0x20, 0x33),
            accent_blue: Color32::from_rgb(0x25, 0x63, 0xeb),
            success_green: Color32::from_rgb(0x10, 0xb9, 0x81),
            warning_amber: Color32::from_rgb(0xf5, 0x9e, 0x0b),
            error_rose: Color32::from_rgb(0xf4, 0x3f, 0x5e),
            text_main: Color32::from_rgb(0xf8, 0xfa, 0xfc),
            text_muted: Color32::from_rgb(0x94, 0xa3, 0xb8),
            text_dim: Color32::from_rgb(0x64, 0x74, 0x8b),
            val_changed: Color32::from_rgb(0x38, 0xbd, 0xf8),

            badge_mod_bg: Color32::from_rgb(0x3d, 0x1e, 0x06),
            badge_mod_border: Color32::from_rgb(0xb4, 0x53, 0x09),
            badge_mod_fg: Color32::from_rgb(0xfb, 0xbf, 0x24),

            badge_add_bg: Color32::from_rgb(0x04, 0x38, 0x28),
            badge_add_border: Color32::from_rgb(0x05, 0x96, 0x69),
            badge_add_fg: Color32::from_rgb(0x34, 0xd3, 0x99),

            badge_rem_bg: Color32::from_rgb(0x3f, 0x0a, 0x17),
            badge_rem_border: Color32::from_rgb(0xbe, 0x12, 0x3c),
            badge_rem_fg: Color32::from_rgb(0xfb, 0x71, 0x85),

            btn_export_bg: Color32::from_rgb(0x04, 0x78, 0x57),

            title_bg: Color32::from_rgb(0x1e, 0x29, 0x3b),
            val_changed_bg: Color32::from_rgb(0x0c, 0x28, 0x42),
            val_changed_border: Color32::from_rgb(0x02, 0x84, 0xc7),
            btn_nav_bg: Color32::from_rgb(0x1e, 0x29, 0x3b),
            btn_nav_border: Color32::from_rgb(0x25, 0x63, 0xeb),
            btn_nav_fg: Color32::from_rgb(0x60, 0xa5, 0xfa),
        }
    }

    pub fn light() -> Self {
        Self {
            bg_window: Color32::from_rgb(0xf1, 0xf5, 0xf9),
            card_bg: Color32::from_rgb(0xff, 0xff, 0xff),
            card_border: Color32::from_rgb(0xcb, 0xd5, 0xe1),
            input_bg: Color32::from_rgb(0xf8, 0xfa, 0xfc),
            surface_hover: Color32::from_rgb(0xe2, 0xe8, 0xf0),
            row_even: Color32::from_rgb(0xff, 0xff, 0xff),
            row_odd: Color32::from_rgb(0xf8, 0xfa, 0xfc),
            row_selected: Color32::from_rgb(0xe0, 0xf2, 0xfe),
            tbl_hdr_bg: Color32::from_rgb(0xe2, 0xe8, 0xf0),
            accent_blue: Color32::from_rgb(0x02, 0x84, 0xc7),
            success_green: Color32::from_rgb(0x05, 0x96, 0x69),
            warning_amber: Color32::from_rgb(0xd9, 0x77, 0x06),
            error_rose: Color32::from_rgb(0xe1, 0x1d, 0x48),
            text_main: Color32::from_rgb(0x0f, 0x17, 0x2a),
            text_muted: Color32::from_rgb(0x47, 0x55, 0x69),
            text_dim: Color32::from_rgb(0x64, 0x74, 0x8b),
            val_changed: Color32::from_rgb(0x02, 0x84, 0xc7),

            badge_mod_bg: Color32::from_rgb(0xfe, 0xf3, 0xc7),
            badge_mod_border: Color32::from_rgb(0xfc, 0xd3, 0x4d),
            badge_mod_fg: Color32::from_rgb(0xb4, 0x53, 0x09),

            badge_add_bg: Color32::from_rgb(0xd1, 0xfa, 0xe5),
            badge_add_border: Color32::from_rgb(0x6e, 0xe7, 0xb7),
            badge_add_fg: Color32::from_rgb(0x04, 0x78, 0x57),

            badge_rem_bg: Color32::from_rgb(0xff, 0xe4, 0xe6),
            badge_rem_border: Color32::from_rgb(0xfd, 0xa4, 0xaf),
            badge_rem_fg: Color32::from_rgb(0xbe, 0x12, 0x3c),

            btn_export_bg: Color32::from_rgb(0x05, 0x96, 0x69),

            title_bg: Color32::from_rgb(0xf1, 0xf5, 0xf9),
            val_changed_bg: Color32::from_rgb(0xe0, 0xf2, 0xfe),
            val_changed_border: Color32::from_rgb(0x02, 0x84, 0xc7),
            btn_nav_bg: Color32::from_rgb(0xe0, 0xf2, 0xfe),
            btn_nav_border: Color32::from_rgb(0x02, 0x84, 0xc7),
            btn_nav_fg: Color32::from_rgb(0x02, 0x84, 0xc7),
        }
    }

    pub fn for_kind(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Dark => Self::dark(),
            ThemeKind::Light => Self::light(),
        }
    }
}

pub fn configure_visuals(ctx: &egui::Context, kind: ThemeKind, tokens: &Tokens) -> egui::Visuals {
    let mut visuals = match kind {
        ThemeKind::Dark => Visuals::dark(),
        ThemeKind::Light => Visuals::light(),
    };

    visuals.panel_fill = tokens.bg_window;
    visuals.window_fill = tokens.card_bg;
    visuals.window_stroke = Stroke::new(1.0, tokens.card_border);
    visuals.window_corner_radius = CornerRadius::same(10);

    visuals.widgets.noninteractive.bg_fill = tokens.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, tokens.card_border);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, tokens.text_main);

    visuals.widgets.inactive.bg_fill = tokens.surface_hover;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, tokens.card_border);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, tokens.text_main);

    visuals.widgets.hovered.bg_fill = tokens.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.5, tokens.accent_blue);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, tokens.text_main);

    visuals.widgets.active.bg_fill = tokens.accent_blue;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, tokens.accent_blue);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);

    visuals.widgets.open.bg_fill = tokens.card_bg;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, tokens.accent_blue);
    visuals.widgets.open.corner_radius = CornerRadius::same(6);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, tokens.text_main);

    visuals.selection.bg_fill = tokens.row_selected;
    visuals.selection.stroke = Stroke::new(1.5, tokens.accent_blue);

    ctx.set_visuals(visuals.clone());
    visuals
}

pub fn font_regular(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Proportional)
}

pub fn font_medium(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("Medium".into()))
}

pub fn font_bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("Bold".into()))
}
