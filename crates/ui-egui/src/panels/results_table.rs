use egui::{
    vec2, Align, Align2, CornerRadius, Layout, Sense, Stroke, Ui, UiBuilder,
};

use crate::state::{classify_result, AppState, ChangeKind, SortColumn};
use crate::theme::{font_bold, font_regular, Tokens};

pub fn render(ui: &mut Ui, state: &mut AppState, tokens: &Tokens) {
    let panel_rect = ui.max_rect();

    // Card background
    ui.painter().rect(
        panel_rect,
        CornerRadius::same(8),
        tokens.card_bg,
        Stroke::new(1.0, tokens.card_border),
        egui::StrokeKind::Inside,
    );

    ui.scope_builder(
        UiBuilder::new().max_rect(panel_rect.shrink2(vec2(8.0, 8.0))),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 3.0);

            let total_width = ui.available_width();
            let fixed_cols_width = 90.0 + 70.0 + 160.0 + 160.0 + 140.0 + (6.0 * 10.0);
            let remaining_width = (total_width - 24.0 - fixed_cols_width).max(200.0);
            let flex_col_width = remaining_width * 0.5;

            // Table Header Row (Height: 34, padding: [0, 12, 0, 12], gap: 10)
            let header_height = 34.0;
            let (hdr_rect, _) = ui.allocate_exact_size(vec2(total_width, header_height), Sense::hover());
            ui.painter().rect(
                hdr_rect,
                CornerRadius::same(6),
                tokens.tbl_hdr_bg,
                Stroke::NONE,
                egui::StrokeKind::Inside,
            );

            ui.scope_builder(
                UiBuilder::new().max_rect(hdr_rect.shrink2(vec2(12.0, 0.0))),
                |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);

                        render_header_col(ui, "Change", 90.0, SortColumn::Change, state, tokens);
                        render_header_col(ui, "Type", 70.0, SortColumn::Type, state, tokens);
                        render_header_col(ui, "Message", 160.0, SortColumn::Message, state, tokens);
                        render_header_col(ui, "Signal", 160.0, SortColumn::Signal, state, tokens);
                        render_header_col(ui, "Property / Field", 140.0, SortColumn::Field, state, tokens);
                        render_header_col(ui, "DBC 1 (Base)", flex_col_width, SortColumn::Dbc1, state, tokens);
                        render_header_col(ui, "DBC 2 (Target)", flex_col_width, SortColumn::Dbc2, state, tokens);
                    });
                },
            );

            // Check if there are results
            if state.filtered_indices.is_empty() {
                ui.allocate_ui_with_layout(
                    vec2(total_width, ui.available_height()),
                    Layout::top_down(Align::Center),
                    |ui| {
                        ui.add_space(ui.available_height() * 0.3);
                        let empty_text = if state.results.is_empty() {
                            "No DBC files compared yet. Choose files above and click 'Compare Files'."
                        } else {
                            "No differences match the current filter criteria."
                        };
                        ui.label(
                            egui::RichText::new(empty_text)
                                .font(font_regular(13.0))
                                .color(tokens.text_dim),
                        );
                    },
                );
                return;
            }

            // Data Rows Scroll Area (Row height: 36, gap: 3)
            let row_height = 36.0;
            let row_step = 39.0;
            let num_rows = state.filtered_indices.len();

            let mut row_to_open_inspector = None;
            let mut row_to_select = None;

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, row_step, num_rows, |ui, row_range| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 3.0);

                    for idx in row_range {
                        let result_idx = state.filtered_indices[idx];
                        let res = &state.results[result_idx];
                        let is_selected = state.selected_row == Some(idx);
                        let change = classify_result(res);

                        let (r_rect, resp) = ui.allocate_exact_size(vec2(total_width, row_height), Sense::click());
                        let is_hovered = resp.hovered();

                        if is_hovered {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }

                        if resp.double_clicked() {
                            row_to_open_inspector = Some(res.clone());
                        } else if resp.clicked() {
                            row_to_select = Some(idx);
                        }

                        let row_bg = if is_selected {
                            tokens.row_selected
                        } else if is_hovered {
                            tokens.surface_hover
                        } else if idx % 2 == 0 {
                            tokens.row_even
                        } else {
                            tokens.row_odd
                        };

                        let stroke = if is_selected {
                            Stroke::new(1.5, tokens.accent_blue)
                        } else {
                            Stroke::NONE
                        };

                        ui.painter().rect(
                            r_rect,
                            CornerRadius::same(6),
                            row_bg,
                            stroke,
                            egui::StrokeKind::Inside,
                        );

                        ui.scope_builder(
                            UiBuilder::new().max_rect(r_rect.shrink2(vec2(12.0, 0.0))),
                            |ui| {
                                ui.horizontal_centered(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(10.0, 0.0);

                                    // Col 1: Change Badge (90x22, cornerRadius 11, font_bold 10)
                                    let (badge_rect, _) = ui.allocate_exact_size(vec2(90.0, 22.0), Sense::hover());
                                    let (b_bg, b_border, b_fg) = match change {
                                        ChangeKind::Modified => (tokens.badge_mod_bg, tokens.badge_mod_border, tokens.badge_mod_fg),
                                        ChangeKind::Added => (tokens.badge_add_bg, tokens.badge_add_border, tokens.badge_add_fg),
                                        ChangeKind::Removed => (tokens.badge_rem_bg, tokens.badge_rem_border, tokens.badge_rem_fg),
                                        ChangeKind::All => (tokens.surface_hover, tokens.card_border, tokens.text_main),
                                    };
                                    ui.painter().rect(
                                        badge_rect,
                                        CornerRadius::same(11),
                                        b_bg,
                                        Stroke::new(1.0, b_border),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().text(
                                        badge_rect.center(),
                                        Align2::CENTER_CENTER,
                                        change.badge_label(),
                                        font_bold(10.0),
                                        b_fg,
                                    );

                                    // Col 2: Type (70px, font_regular 11)
                                    let (t_rect, _) = ui.allocate_exact_size(vec2(70.0, row_height), Sense::hover());
                                    ui.painter().text(
                                        t_rect.left_center(),
                                        Align2::LEFT_CENTER,
                                        &res.result_type,
                                        font_regular(11.0),
                                        tokens.text_muted,
                                    );

                                    // Col 3: Message (160px, font_bold 11, text_main)
                                    let (m_rect, _) = ui.allocate_exact_size(vec2(160.0, row_height), Sense::hover());
                                    ui.painter().text(
                                        m_rect.left_center(),
                                        Align2::LEFT_CENTER,
                                        &res.message,
                                        font_bold(11.0),
                                        tokens.text_main,
                                    );

                                    // Col 4: Signal (160px, font_regular 11)
                                    let (s_rect, _) = ui.allocate_exact_size(vec2(160.0, row_height), Sense::hover());
                                    let sig_txt = if res.signal.is_empty() { "—" } else { &res.signal };
                                    ui.painter().text(
                                        s_rect.left_center(),
                                        Align2::LEFT_CENTER,
                                        sig_txt,
                                        font_regular(11.0),
                                        if res.signal.is_empty() { tokens.text_dim } else { tokens.text_muted },
                                    );

                                    // Col 5: Field (140px, font_regular 11)
                                    let (f_rect, _) = ui.allocate_exact_size(vec2(140.0, row_height), Sense::hover());
                                    ui.painter().text(
                                        f_rect.left_center(),
                                        Align2::LEFT_CENTER,
                                        &res.field,
                                        font_regular(11.0),
                                        tokens.text_muted,
                                    );

                                    // Col 6: DBC 1 (Base) (flex width, font_regular 11)
                                    let (d1_rect, _) = ui.allocate_exact_size(vec2(flex_col_width, row_height), Sense::hover());
                                    let d1_color = if res.dbc1.eq_ignore_ascii_case("no") {
                                        tokens.error_rose
                                    } else {
                                        tokens.text_muted
                                    };
                                    ui.painter().text(
                                        d1_rect.left_center(),
                                        Align2::LEFT_CENTER,
                                        &res.dbc1,
                                        font_regular(11.0),
                                        d1_color,
                                    );

                                    // Col 7: DBC 2 (Target) (flex width, font_bold 11)
                                    let (d2_rect, _) = ui.allocate_exact_size(vec2(flex_col_width, row_height), Sense::hover());
                                    let d2_color = if res.dbc2.eq_ignore_ascii_case("no") {
                                        tokens.error_rose
                                    } else {
                                        tokens.val_changed
                                    };
                                    ui.painter().text(
                                        d2_rect.left_center(),
                                        Align2::LEFT_CENTER,
                                        &res.dbc2,
                                        font_bold(11.0),
                                        d2_color,
                                    );
                                });
                            },
                        );
                    }
                });

            if let Some(item) = row_to_open_inspector {
                // Always open Level 1: Message Inspector so the user sees the full message
                // overview and all differing signals. From Level 1, clicking 'Inspect →'
                // drills down to Level 2: Signal Inspector.
                state.open_message_inspector(&item.message);
            }
            if let Some(idx) = row_to_select {
                state.selected_row = Some(idx);
            }
        },
    );
}

fn render_header_col(
    ui: &mut Ui,
    title: &str,
    width: f32,
    col: SortColumn,
    state: &mut AppState,
    tokens: &Tokens,
) {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if resp.clicked() {
        state.toggle_sort(col);
    }

    let sort_arrow = if state.sort_column == Some(col) {
        if state.sort_ascending { " ▲" } else { " ▼" }
    } else {
        " ▼"
    };

    ui.painter().text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        format!("{}{}", title, sort_arrow),
        font_bold(11.0),
        tokens.text_main,
    );
}
