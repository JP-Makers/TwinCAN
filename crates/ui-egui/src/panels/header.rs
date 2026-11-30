use egui::{Color32, CornerRadius, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::icons;
use crate::state::{AppState, ChangeKind};
use crate::theme::{ThemeKind, ThemePreference, Tokens, font_bold, font_regular};

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    tokens: &Tokens,
    current_theme: ThemeKind,
) -> bool {
    let mut theme_toggled = false;
    let header_width = ui.available_width();
    let header_height = 56.0;

    let (outer_rect, _) = ui.allocate_exact_size(vec2(header_width, header_height), Sense::hover());

    // Draw background card frame
    ui.painter().rect(
        outer_rect,
        CornerRadius::same(8),
        tokens.card_bg,
        Stroke::new(1.0, tokens.card_border),
        egui::StrokeKind::Inside,
    );

    // 1. Left: Brand (padding: [8, 16, 8, 16], height: 38, gap: 10)
    let brand_rect = Rect::from_min_size(outer_rect.min + vec2(16.0, 9.0), vec2(280.0, 38.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(brand_rect), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 0.0);

            // Logo (36x36)
            ui.add(icons::app_logo().fit_to_exact_size(vec2(36.0, 36.0)));

            // Title & Tagline
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                    ui.label(
                        egui::RichText::new("TwinCAN")
                            .font(font_bold(18.0))
                            .color(tokens.text_main),
                    );

                    // Version badge
                    let (badge_bg, badge_stroke, badge_fg) = match current_theme {
                        ThemeKind::Dark => (
                            Color32::from_rgb(0x1e, 0x29, 0x3b),
                            Color32::from_rgb(0x33, 0x41, 0x55),
                            Color32::from_rgb(0x38, 0xbd, 0xf8),
                        ),
                        ThemeKind::Light => (
                            Color32::from_rgb(0x02, 0x84, 0xc7),
                            Color32::from_rgb(0x03, 0x69, 0xa1),
                            Color32::WHITE,
                        ),
                    };

                    egui::Frame::NONE
                        .fill(badge_bg)
                        .stroke(Stroke::new(1.0, badge_stroke))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(egui::Margin::symmetric(5, 1))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                                    .font(font_bold(10.0))
                                    .color(badge_fg),
                            );
                        });
                });

                ui.label(
                    egui::RichText::new("CAN DBC File Diff & Comparison Tool")
                        .font(font_regular(11.0))
                        .color(tokens.text_muted),
                );
            });
        });
    });

    // 2. Right: Theme Toggle Button (fixed to right margin 16, height 32, surface_hover bg)
    let btn_width = 128.0;
    let btn_height = 32.0;
    let btn_pos = outer_rect.right_center() - vec2(16.0 + btn_width, btn_height * 0.5);
    let btn_rect = Rect::from_min_size(btn_pos, vec2(btn_width, btn_height));
    let btn_resp = ui.interact(
        btn_rect,
        ui.scope_id().with("theme_toggle_btn"),
        Sense::click(),
    );
    let is_hovered = btn_resp.hovered();

    let is_dark = current_theme == ThemeKind::Dark;
    let theme_label = if is_dark {
        "   Dark Mode   "
    } else {
        "   Light Mode   "
    };

    ui.painter().rect(
        btn_rect,
        CornerRadius::same(6),
        tokens.surface_hover,
        Stroke::new(
            1.0,
            if is_hovered {
                tokens.accent_blue
            } else {
                tokens.card_border
            },
        ),
        egui::StrokeKind::Inside,
    );

    let icon_img = if is_dark {
        icons::icon_moon()
    } else {
        icons::icon_sun()
    };

    let content_rect = btn_rect.shrink2(vec2(8.0, 6.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
            ui.add(icon_img.fit_to_exact_size(vec2(14.0, 14.0)));
            ui.label(
                egui::RichText::new(theme_label)
                    .font(font_regular(11.0))
                    .color(tokens.text_main),
            );
        });
    });

    if is_hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if btn_resp.clicked() {
        state.theme_pref = match current_theme {
            ThemeKind::Dark => ThemePreference::Light,
            ThemeKind::Light => ThemePreference::Dark,
        };
        theme_toggled = true;
    }

    // 3. Center: Filter Chips (precisely centered in space between Brand and Theme Button)
    let brand_right = outer_rect.min.x + 16.0 + 264.0 + 16.0;
    let theme_left = btn_rect.min.x - 16.0;
    let center_x = (brand_right + theme_left) * 0.5;

    let chip1_text = format!("All Changes ({})", state.counts.total);
    let chip2_text = format!("● Modified ({})", state.counts.modified);
    let chip3_text = format!("+ Added ({})", state.counts.added);
    let chip4_text = format!("- Removed ({})", state.counts.removed);

    // Approximate width of chips: padding (24) + text width
    let w1 = (chip1_text.len() as f32 * 6.5 + 24.0).max(115.0);
    let w2 = (chip2_text.len() as f32 * 6.5 + 24.0).max(110.0);
    let w3 = (chip3_text.len() as f32 * 6.5 + 24.0).max(95.0);
    let w4 = (chip4_text.len() as f32 * 6.5 + 24.0).max(105.0);
    let gap = 8.0;
    let total_chips_w = w1 + w2 + w3 + w4 + 3.0 * gap;

    let chips_start_x = center_x - (total_chips_w * 0.5);
    let chips_y = outer_rect.center().y - 14.0;

    let chips_rect = Rect::from_min_size(pos2(chips_start_x, chips_y), vec2(total_chips_w, 28.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(chips_rect), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(gap, 0.0);

            // 1. All Changes Chip
            render_chip(
                ui,
                &chip1_text,
                state.change_filter == ChangeKind::All,
                tokens.surface_hover,
                tokens.accent_blue,
                tokens.text_main,
                tokens,
                || {
                    state.change_filter = ChangeKind::All;
                    state.update_filter();
                },
            );

            // 2. Modified Chip
            render_chip(
                ui,
                &chip2_text,
                state.change_filter == ChangeKind::Modified,
                tokens.badge_mod_bg,
                tokens.badge_mod_border,
                tokens.badge_mod_fg,
                tokens,
                || {
                    state.change_filter = ChangeKind::Modified;
                    state.update_filter();
                },
            );

            // 3. Added Chip
            render_chip(
                ui,
                &chip3_text,
                state.change_filter == ChangeKind::Added,
                tokens.badge_add_bg,
                tokens.badge_add_border,
                tokens.badge_add_fg,
                tokens,
                || {
                    state.change_filter = ChangeKind::Added;
                    state.update_filter();
                },
            );

            // 4. Removed Chip
            render_chip(
                ui,
                &chip4_text,
                state.change_filter == ChangeKind::Removed,
                tokens.badge_rem_bg,
                tokens.badge_rem_border,
                tokens.badge_rem_fg,
                tokens,
                || {
                    state.change_filter = ChangeKind::Removed;
                    state.update_filter();
                },
            );
        });
    });

    theme_toggled
}

fn render_chip<F: FnOnce()>(
    ui: &mut Ui,
    label: &str,
    is_active: bool,
    bg: Color32,
    border: Color32,
    fg: Color32,
    tokens: &Tokens,
    on_click: F,
) {
    let stroke_width = if is_active { 1.5 } else { 1.0 };
    let stroke_color = if is_active {
        tokens.accent_blue
    } else {
        border
    };

    let text = egui::RichText::new(label).font(font_bold(11.0)).color(fg);

    let frame = egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(stroke_width, stroke_color))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(12, 5));

    let res = frame.show(ui, |ui| {
        ui.label(text);
    });

    let resp = ui.interact(res.response.rect, res.response.id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        on_click();
    }
}
