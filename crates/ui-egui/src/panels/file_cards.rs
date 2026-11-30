use egui::{
    vec2, Align2, CornerRadius, Rect, Sense, Stroke, Ui, UiBuilder,
};
use std::path::PathBuf;

use crate::state::AppState;
use crate::theme::{font_bold, font_regular, Tokens};

pub fn render(ui: &mut Ui, state: &mut AppState, tokens: &Tokens) {
    let total_width = ui.available_width();
    let card_height = 78.0;
    let gap = 12.0;
    let card_width = (total_width - gap) * 0.5;

    // Explicitly allocate exact height 78.0 so parent layout does not overlap next widget
    let (outer_rect, _) = ui.allocate_exact_size(vec2(total_width, card_height), Sense::hover());

    let card1_rect = Rect::from_min_size(outer_rect.min, vec2(card_width, card_height));
    let card2_rect = Rect::from_min_size(outer_rect.min + vec2(card_width + gap, 0.0), vec2(card_width, card_height));

    let hover_pos = ui.input(|i| i.pointer.hover_pos());
    let is_dragging = ui.input(|i| !i.raw.hovered_files.is_empty());
    let is_card1_drag = is_dragging && hover_pos.map(|p| card1_rect.contains(p)).unwrap_or(false);
    let is_card2_drag = is_dragging && hover_pos.map(|p| card2_rect.contains(p)).unwrap_or(false);

    // Check dropped files in egui
    let dropped_files = ui.input(|i| i.raw.dropped_files.clone());
    let mut dropped_paths: Vec<PathBuf> = Vec::new();
    for f in dropped_files {
        let p = f.path();
        if p.extension().map(|e| e.eq_ignore_ascii_case("dbc")).unwrap_or(false) {
            dropped_paths.push(p.to_path_buf());
        }
    }

    // Handle dropped files - supports repeated drag-and-drop replacements
    if !dropped_paths.is_empty() {
        if dropped_paths.len() >= 2 {
            state.load_file1(dropped_paths[0].clone());
            state.load_file2(dropped_paths[1].clone());
        } else {
            let file = dropped_paths[0].clone();
            let drop_on_card1 = hover_pos.is_some_and(|p| card1_rect.contains(p));
            let drop_on_card2 = hover_pos.is_some_and(|p| card2_rect.contains(p));
            if drop_on_card1 || (!drop_on_card2 && state.file1_path.is_none()) {
                state.load_file1(file);
            } else {
                state.load_file2(file);
            }
        }
    }

    let file1_summary = state.file1_meta.as_ref().map(|m| m.summary()).unwrap_or_else(|| "No file loaded".to_string());
    let file1_path = state.file1_path.clone();
    let file2_summary = state.file2_meta.as_ref().map(|m| m.summary()).unwrap_or_else(|| "No file loaded".to_string());
    let file2_path = state.file2_path.clone();

    // Card 1: BASE DBC
    render_file_card(
        ui,
        card1_rect,
        "BASE DBC (File 1)",
        file1_summary,
        file1_path.as_ref(),
        tokens,
        is_card1_drag,
        |picked| {
            state.load_file1(picked);
        },
    );

    // Card 2: TARGET DBC
    render_file_card(
        ui,
        card2_rect,
        "TARGET DBC (File 2)",
        file2_summary,
        file2_path.as_ref(),
        tokens,
        is_card2_drag,
        |picked| {
            state.load_file2(picked);
        },
    );
}

fn render_file_card<F: FnOnce(PathBuf)>(
    ui: &mut Ui,
    card_rect: Rect,
    title: &str,
    meta: String,
    path_opt: Option<&PathBuf>,
    tokens: &Tokens,
    is_drag_hovered: bool,
    on_file_selected: F,
) {
    let border_stroke = if is_drag_hovered {
        Stroke::new(2.0, tokens.accent_blue)
    } else {
        Stroke::new(1.0, tokens.card_border)
    };

    ui.painter().rect(
        card_rect,
        CornerRadius::same(8),
        tokens.card_bg,
        border_stroke,
        egui::StrokeKind::Inside,
    );

    ui.scope_builder(
        UiBuilder::new().max_rect(card_rect.shrink2(vec2(12.0, 8.0))),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 6.0);

            // Header Row (height: 18, gap: 8)
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                ui.label(
                    egui::RichText::new(title)
                        .font(font_bold(11.0))
                        .color(tokens.text_main),
                );
                ui.label(
                    egui::RichText::new(meta)
                        .font(font_regular(10.0))
                        .color(tokens.text_dim),
                );
            });

            // Input Row (height: 30, gap: 8)
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                let row_width = ui.available_width();
                let btn_width = 84.0;
                let path_width = (row_width - btn_width - 8.0).max(100.0);

                // Path box (height: 30, padding: [6, 10, 6, 10])
                let (p_rect, _) = ui.allocate_exact_size(vec2(path_width, 30.0), Sense::hover());
                ui.painter().rect(
                    p_rect,
                    CornerRadius::same(6),
                    tokens.input_bg,
                    Stroke::new(1.0, tokens.card_border),
                    egui::StrokeKind::Inside,
                );

                // Path text display & trimming logic
                let (display_txt, text_color) = if let Some(path) = path_opt {
                    let full_path = path.to_string_lossy().to_string();
                    let max_chars = 46;
                    let trimmed = if full_path.len() > max_chars {
                        let cut = full_path.len() - (max_chars - 3);
                        if let Some(slash_idx) = full_path[cut..].find('/') {
                            format!("...{}", &full_path[cut + slash_idx..])
                        } else {
                            format!("...{}", &full_path[cut..])
                        }
                    } else {
                        full_path
                    };
                    (trimmed, tokens.text_main)
                } else {
                    ("Browse... or drag and drop .dbc file here".to_string(), tokens.text_dim)
                };

                ui.painter().text(
                    p_rect.left_center() + vec2(10.0, 0.0),
                    Align2::LEFT_CENTER,
                    display_txt,
                    font_regular(11.0),
                    text_color,
                );

                // Browse Button (height: 30, padding: [6, 14, 6, 14], fill: surface_hover)
                let (b_rect, b_resp) = ui.allocate_exact_size(vec2(btn_width, 30.0), Sense::click());
                let b_hover = b_resp.hovered();

                ui.painter().rect(
                    b_rect,
                    CornerRadius::same(6),
                    tokens.surface_hover,
                    Stroke::new(1.0, if b_hover { tokens.accent_blue } else { tokens.card_border }),
                    egui::StrokeKind::Inside,
                );

                ui.painter().text(
                    b_rect.center(),
                    Align2::CENTER_CENTER,
                    "Browse...",
                    font_bold(11.0),
                    tokens.text_main,
                );

                if b_hover {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }

                if b_resp.clicked() {
                    let dialog = rfd::FileDialog::new()
                        .set_title(title)
                        .add_filter("CAN Database (*.dbc)", &["dbc"]);
                    if let Some(picked) = dialog.pick_file() {
                        on_file_selected(picked);
                    }
                }
            });
        },
    );
}
