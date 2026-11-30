use egui::{Align, Align2, Color32, CornerRadius, Layout, Sense, Stroke, Ui, UiBuilder, vec2};
use std::collections::BTreeMap;
use twincan_engine::{ComparisonResult, format_receivers};

use crate::icons::icon_search;
use crate::state::{AppState, ChangeKind, classify_result};
use crate::theme::{Tokens, font_bold, font_medium, font_regular};

pub fn render(ctx: &egui::Context, state: &mut AppState, tokens: &Tokens) {
    let msg_name = match state.inspector_message.clone() {
        Some(m) => m,
        None => return,
    };

    let mut close = false;
    let mut go_back = false;
    let mut signal_to_open: Option<String> = None;

    // Determine if we are in Level 1 (Message Inspector) or Level 2 (Signal Inspector)
    let selected_signal = state.inspector_signal.clone();

    let title_text = if let Some(ref sig) = selected_signal {
        format!("Signal Inspector — {}", sig)
    } else {
        format!("Message Inspector — {}", msg_name)
    };

    egui::Window::new("twincan_inspector_dialog")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .pivot(Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .min_width(740.0)
        .max_width(740.0)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_window)
                .stroke(Stroke::new(1.0, tokens.card_border))
                .corner_radius(CornerRadius::same(10))
                .shadow(egui::Shadow {
                    offset: [0, 12],
                    blur: 32,
                    spread: 0,
                    color: Color32::from_black_alpha(100),
                }),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);

            // ==========================================
            // 1. CUSTOM TOP TITLE BAR (Height: 38px)
            // ==========================================
            let title_bar_height = 38.0;
            let (t_rect, _) = ui
                .allocate_exact_size(vec2(ui.available_width(), title_bar_height), Sense::hover());

            // Fill title bar with tokens.title_bg and round only top corners
            ui.painter().rect(
                t_rect,
                CornerRadius {
                    nw: 10,
                    ne: 10,
                    sw: 0,
                    se: 0,
                },
                tokens.title_bg,
                Stroke::NONE,
                egui::StrokeKind::Inside,
            );

            // Bottom border of title bar
            ui.painter().line_segment(
                [
                    egui::pos2(t_rect.min.x, t_rect.max.y),
                    egui::pos2(t_rect.max.x, t_rect.max.y),
                ],
                Stroke::new(1.0, tokens.card_border),
            );

            // Title Bar contents: Icon + Title + Close button
            let inner_t_rect = t_rect.shrink2(vec2(16.0, 0.0));
            ui.scope_builder(UiBuilder::new().max_rect(inner_t_rect), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);

                    // Search icon
                    ui.add(
                        icon_search()
                            .tint(tokens.accent_blue)
                            .fit_to_exact_size(vec2(14.0, 14.0)),
                    );

                    // Title Text (bounded to leave room for the right close button)
                    let title_max_w = (ui.available_width() - 32.0).max(80.0);
                    ui.allocate_ui_with_layout(
                        vec2(title_max_w, title_bar_height),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&title_text)
                                        .font(font_bold(13.0))
                                        .color(tokens.text_main),
                                )
                                .truncate(),
                            );
                        },
                    );

                    // Close Button on Right
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (c_rect, c_resp) =
                            ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                        let is_c_hover = c_resp.hovered();

                        if is_c_hover {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            ui.painter().rect(
                                c_rect,
                                CornerRadius::same(4),
                                tokens.surface_hover,
                                Stroke::NONE,
                                egui::StrokeKind::Inside,
                            );
                        }

                        if c_resp.clicked() {
                            close = true;
                        }

                        let cross_fg = if is_c_hover {
                            tokens.text_main
                        } else {
                            tokens.text_dim
                        };
                        ui.painter().text(
                            c_rect.center(),
                            Align2::CENTER_CENTER,
                            "×",
                            font_bold(16.0),
                            cross_fg,
                        );
                    });
                });
            });

            // ==========================================
            // 2. CONTENT CONTAINER (Padding: 16px, Gap: 12px)
            // ==========================================
            egui::Frame::NONE
                .inner_margin(egui::Margin {
                    left: 16,
                    right: 16,
                    top: 14,
                    bottom: 14,
                })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 12.0);

                    if let Some(ref sig_name) = selected_signal {
                        // ==========================================
                        // LEVEL 2: SIGNAL DETAIL INSPECTOR
                        // ==========================================
                        render_signal_level(ui, &msg_name, sig_name, state, tokens, &mut go_back);
                    } else {
                        // ==========================================
                        // LEVEL 1: MESSAGE INSPECTOR (ALL SIGNALS)
                        // ==========================================
                        render_message_level(ui, &msg_name, state, tokens, &mut signal_to_open);
                    }
                });
        });

    if let Some(sig) = signal_to_open {
        state.open_signal_inspector(&sig);
    }

    if go_back {
        state.inspector_signal = None;
    }

    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        if state.inspector_signal.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            // Esc in Level 2 goes back to Level 1
            state.inspector_signal = None;
        } else {
            // × button or Esc in Level 1 closes the modal
            state.close_inspector();
        }
    }
}

/// Fixed column geometry for the signals table to guarantee 100% pixel-perfect column alignment
struct InspectorTableCols {
    sig: egui::Rect,
    status: egui::Rect,
    diff: egui::Rect,
    action: egui::Rect,
}

fn compute_table_cols(row_rect: egui::Rect) -> InspectorTableCols {
    let pad_x = 12.0;
    let min_x = row_rect.min.x + pad_x;
    let max_x = row_rect.max.x - pad_x;
    let y_min = row_rect.min.y;
    let y_max = row_rect.max.y;

    // Col 0: Signal Name (Fixed 200px width with automatic truncation)
    let sig_w = 200.0;
    let sig = egui::Rect::from_min_max(egui::pos2(min_x, y_min), egui::pos2(min_x + sig_w, y_max));

    // Col 1: Change Status Badge (Fixed 96px width, exactly centered 86x22px capsule)
    let status_x = sig.max.x + 10.0;
    let status_w = 96.0;
    let status = egui::Rect::from_min_max(
        egui::pos2(status_x, y_min),
        egui::pos2(status_x + status_w, y_max),
    );

    // Col 3: Action Button (Fixed 90px width, right-aligned)
    let action_w = 90.0;
    let action_x = max_x - action_w;
    let action = egui::Rect::from_min_max(egui::pos2(action_x, y_min), egui::pos2(max_x, y_max));

    // Col 2: Differing Properties (Flexible width between Status and Action columns)
    let diff_x = status.max.x + 12.0;
    let diff_max_x = (action.min.x - 12.0).max(diff_x + 30.0);
    let diff = egui::Rect::from_min_max(egui::pos2(diff_x, y_min), egui::pos2(diff_max_x, y_max));

    InspectorTableCols {
        sig,
        status,
        diff,
        action,
    }
}

/// Draws a status badge pill inside the given rectangle.
fn draw_badge(ui: &mut Ui, rect: egui::Rect, change: ChangeKind, tokens: &Tokens, font_size: f32) {
    let (bg, border, fg) = match change {
        ChangeKind::Modified => (
            tokens.badge_mod_bg,
            tokens.badge_mod_border,
            tokens.badge_mod_fg,
        ),
        ChangeKind::Added => (
            tokens.badge_add_bg,
            tokens.badge_add_border,
            tokens.badge_add_fg,
        ),
        ChangeKind::Removed => (
            tokens.badge_rem_bg,
            tokens.badge_rem_border,
            tokens.badge_rem_fg,
        ),
        ChangeKind::All => (tokens.surface_hover, tokens.card_border, tokens.text_main),
    };

    let radius = (rect.height() * 0.5) as u8;
    ui.painter().rect(
        rect,
        CornerRadius::same(radius),
        bg,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        change.badge_label(),
        font_bold(font_size),
        fg,
    );
}

/// Level 1: Displays the Message overview and all differing signals in that message
fn render_message_level(
    ui: &mut Ui,
    msg_name: &str,
    state: &AppState,
    tokens: &Tokens,
    signal_to_open: &mut Option<String>,
) {
    // Collect all differences for this message
    let mut msg_prop_diffs = Vec::new();
    let mut signals_map: BTreeMap<String, Vec<&ComparisonResult>> = BTreeMap::new();

    for r in &state.results {
        if r.message == msg_name {
            if r.result_type.eq_ignore_ascii_case("signal") && !r.signal.is_empty() {
                signals_map.entry(r.signal.clone()).or_default().push(r);
            } else {
                msg_prop_diffs.push(r);
            }
        }
    }

    // Determine message overall change badge
    let msg_change = if msg_prop_diffs
        .iter()
        .any(|d| d.field == "Exists" && d.dbc1.eq_ignore_ascii_case("no"))
    {
        ChangeKind::Added
    } else if msg_prop_diffs
        .iter()
        .any(|d| d.field == "Exists" && d.dbc2.eq_ignore_ascii_case("no"))
    {
        ChangeKind::Removed
    } else {
        ChangeKind::Modified
    };

    // If the entire message is Added or Removed, populate signals from the corresponding DBC
    let mut synthetic_signals = Vec::new();
    if signals_map.is_empty() {
        if msg_change == ChangeKind::Added {
            if let Some(ref dbc) = state.file2_dbc {
                if let Some(m) = dbc.messages.iter().find(|m| m.message_name() == msg_name) {
                    for s in &m.signals {
                        synthetic_signals.push((
                            s.name().to_string(),
                            ChangeKind::Added,
                            "Signal exists in Target DBC only".to_string(),
                        ));
                    }
                }
            }
        } else if msg_change == ChangeKind::Removed {
            if let Some(ref dbc) = state.file1_dbc {
                if let Some(m) = dbc.messages.iter().find(|m| m.message_name() == msg_name) {
                    for s in &m.signals {
                        synthetic_signals.push((
                            s.name().to_string(),
                            ChangeKind::Removed,
                            "Signal exists in Base DBC only".to_string(),
                        ));
                    }
                }
            }
        }
    }

    // Query DBC metadata for message details
    let total_signals_display = if !synthetic_signals.is_empty() {
        synthetic_signals.len()
    } else {
        signals_map.len()
    };
    let (msg_id_str, dlc_str, transmitter_str, total_sig_count) =
        query_message_metadata(msg_name, state, total_signals_display);

    // 1. Message Summary Banner Card
    egui::Frame::NONE
        .fill(tokens.card_bg)
        .stroke(Stroke::new(1.0, tokens.card_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            let row_h = 36.0;
            let (row_rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());

            // Status Badge Pill (Fixed 86x24px, vertically centered)
            let b_rect = egui::Rect::from_min_size(
                egui::pos2(row_rect.min.x, row_rect.center().y - 12.0),
                vec2(86.0, 24.0),
            );
            draw_badge(ui, b_rect, msg_change, tokens, 10.0);

            // Right Summary Pill (Fixed 170x26px, vertically centered)
            let pill_text = if msg_change == ChangeKind::Added {
                format!("{} Signals in New Message", total_signals_display)
            } else if msg_change == ChangeKind::Removed {
                format!("{} Signals Removed", total_signals_display)
            } else if total_sig_count > 0 && total_sig_count >= total_signals_display {
                format!(
                    "{} of {} Signals Differ",
                    total_signals_display, total_sig_count
                )
            } else {
                format!("{} Signals Differ", total_signals_display)
            };

            let pill_w = 170.0;
            let p_rect = egui::Rect::from_min_size(
                egui::pos2(row_rect.max.x - pill_w, row_rect.center().y - 13.0),
                vec2(pill_w, 26.0),
            );
            ui.painter().rect(
                p_rect,
                CornerRadius::same(13),
                tokens.val_changed_bg,
                Stroke::new(1.0, tokens.val_changed_border),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                p_rect.center(),
                Align2::CENTER_CENTER,
                pill_text,
                font_bold(10.0),
                tokens.val_changed,
            );

            // Message Name and Subtitle Metadata Column (strictly bounded & centered)
            let text_x = b_rect.max.x + 16.0;
            let text_max_x = (p_rect.min.x - 16.0).max(text_x + 40.0);
            let text_rect = egui::Rect::from_min_max(
                egui::pos2(text_x, row_rect.min.y),
                egui::pos2(text_max_x, row_rect.max.y),
            );

            let title_text = if msg_id_str != "0x---" {
                format!("{} (ID: {})", msg_name, msg_id_str)
            } else {
                msg_name.to_string()
            };

            let mut meta_parts = Vec::new();
            meta_parts.push(format!("DLC: {}", dlc_str));
            if let Some(cycle_diff) = msg_prop_diffs.iter().find(|d| {
                d.field.eq_ignore_ascii_case("Cycle Time")
                    || d.field.eq_ignore_ascii_case("CycleTime")
            }) {
                meta_parts.push(format!(
                    "Cycle Time: {} → {}",
                    cycle_diff.dbc1, cycle_diff.dbc2
                ));
            }
            meta_parts.push(format!("Transmitter: {}", transmitter_str));
            let meta_text = meta_parts.join("  •  ");

            ui.scope_builder(UiBuilder::new().max_rect(text_rect), |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&title_text)
                                .font(font_bold(14.0))
                                .color(tokens.text_main),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&title_text);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&meta_text)
                                .font(font_regular(10.0))
                                .color(tokens.text_muted),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&meta_text);
                });
            });
        });

    // 2. Message Property Differences (Frame Diff Card, height: 52)
    if !msg_prop_diffs.is_empty() {
        egui::Frame::NONE
            .fill(tokens.card_bg)
            .stroke(Stroke::new(1.0, tokens.card_border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(14, 8))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 6.0);
                for diff in &msg_prop_diffs {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                        ui.label(
                            egui::RichText::new("FRAME DIFF:")
                                .font(font_bold(10.0))
                                .color(tokens.text_dim),
                        );
                        ui.label(
                            egui::RichText::new(format!("{}:", diff.field))
                                .font(font_bold(11.0))
                                .color(tokens.text_main),
                        );
                        ui.label(
                            egui::RichText::new(format!("DBC 1: {}", diff.dbc1))
                                .font(font_regular(11.0))
                                .color(tokens.text_muted),
                        );
                        ui.label(
                            egui::RichText::new("→")
                                .font(font_bold(12.0))
                                .color(tokens.text_dim),
                        );
                        egui::Frame::NONE
                            .fill(tokens.val_changed_bg)
                            .stroke(Stroke::new(1.0, tokens.val_changed_border))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 3))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(format!("DBC 2: {}", diff.dbc2))
                                        .font(font_bold(11.0))
                                        .color(tokens.val_changed),
                                );
                            });
                    });
                }
            });
    }

    // 3. Differing Signals Section Title
    ui.label(
        egui::RichText::new(format!(
            "DIFFERING SIGNALS IN THIS MESSAGE ({})",
            total_signals_display
        ))
        .font(font_bold(10.0))
        .color(tokens.text_dim),
    );

    // 4. Differing Signals List Table
    if total_signals_display == 0 {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 60.0),
            Layout::top_down(Align::Center),
            |ui| {
                ui.add_space(15.0);
                ui.label(
                    egui::RichText::new(
                        "No signal differences in this message (message attributes only).",
                    )
                    .font(font_regular(12.0))
                    .color(tokens.text_dim),
                );
            },
        );
    } else {
        let table_width = ui.available_width();

        // Signals Table Header (height: 28)
        let header_h = 28.0;
        let (hdr_rect, _) = ui.allocate_exact_size(vec2(table_width, header_h), Sense::hover());
        ui.painter().rect(
            hdr_rect,
            CornerRadius::same(4),
            tokens.tbl_hdr_bg,
            Stroke::NONE,
            egui::StrokeKind::Inside,
        );

        let cols = compute_table_cols(hdr_rect);
        ui.painter().text(
            egui::pos2(cols.sig.min.x, cols.sig.center().y),
            Align2::LEFT_CENTER,
            "Signal Name",
            font_bold(10.0),
            tokens.text_dim,
        );
        ui.painter().text(
            cols.status.center(),
            Align2::CENTER_CENTER,
            "Change Status",
            font_bold(10.0),
            tokens.text_dim,
        );
        ui.painter().text(
            egui::pos2(cols.diff.min.x, cols.diff.center().y),
            Align2::LEFT_CENTER,
            "Differing Properties",
            font_bold(10.0),
            tokens.text_dim,
        );
        ui.painter().text(
            cols.action.center(),
            Align2::CENTER_CENTER,
            "Action",
            font_bold(10.0),
            tokens.text_dim,
        );

        // Signals Table Rows (ScrollArea)
        let scroll_h = if msg_prop_diffs.is_empty() {
            360.0
        } else {
            310.0
        };
        egui::ScrollArea::vertical()
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 4.0);

                // Render real signals from signals_map, or synthetic signals for added/removed message
                if !synthetic_signals.is_empty() {
                    for (idx, (sig_name, s_change, fields_str)) in
                        synthetic_signals.iter().enumerate()
                    {
                        render_signal_row(
                            ui,
                            table_width,
                            idx,
                            sig_name,
                            *s_change,
                            fields_str,
                            tokens,
                            signal_to_open,
                        );
                    }
                } else {
                    for (idx, (sig_name, sig_diffs)) in signals_map.iter().enumerate() {
                        let sig_change = if sig_diffs
                            .iter()
                            .any(|d| d.field == "Exists" && d.dbc1.eq_ignore_ascii_case("no"))
                        {
                            ChangeKind::Added
                        } else if sig_diffs
                            .iter()
                            .any(|d| d.field == "Exists" && d.dbc2.eq_ignore_ascii_case("no"))
                        {
                            ChangeKind::Removed
                        } else {
                            ChangeKind::Modified
                        };

                        let fields_str = if sig_diffs.len() == 1 {
                            if sig_change == ChangeKind::Added {
                                "Signal exists in Target DBC only".to_string()
                            } else if sig_change == ChangeKind::Removed {
                                "Signal exists in Base DBC only".to_string()
                            } else {
                                format!(
                                    "1 field ({}: {} → {})",
                                    sig_diffs[0].field, sig_diffs[0].dbc1, sig_diffs[0].dbc2
                                )
                            }
                        } else {
                            let names: Vec<&str> =
                                sig_diffs.iter().map(|d| d.field.as_str()).collect();
                            let preview = names.join(", ");
                            if preview.len() > 36 {
                                format!("{} fields ({}...)", sig_diffs.len(), &preview[..32])
                            } else {
                                format!("{} fields ({})", sig_diffs.len(), preview)
                            }
                        };

                        render_signal_row(
                            ui,
                            table_width,
                            idx,
                            sig_name,
                            sig_change,
                            &fields_str,
                            tokens,
                            signal_to_open,
                        );
                    }
                }
            });
    }

    // 5. Bottom Helper Tip
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
        ui.label(
            egui::RichText::new("•")
                .font(font_bold(12.0))
                .color(tokens.accent_blue),
        );
        ui.label(
            egui::RichText::new(
                "Double-click any signal row to inspect its exact field differences side-by-side.",
            )
            .font(font_regular(10.0))
            .color(tokens.text_dim),
        );
    });
}

fn render_signal_row(
    ui: &mut Ui,
    table_width: f32,
    idx: usize,
    sig_name: &str,
    sig_change: ChangeKind,
    fields_str: &str,
    tokens: &Tokens,
    signal_to_open: &mut Option<String>,
) {
    let row_h = 42.0;
    let (r_rect, r_resp) = ui.allocate_exact_size(vec2(table_width, row_h), Sense::click());
    let is_hover = r_resp.hovered();

    if is_hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if r_resp.double_clicked() {
        *signal_to_open = Some(sig_name.to_string());
    }

    let row_bg = if is_hover {
        tokens.surface_hover
    } else if idx.is_multiple_of(2) {
        tokens.row_even
    } else {
        tokens.row_odd
    };

    ui.painter().rect(
        r_rect,
        CornerRadius::same(6),
        row_bg,
        if is_hover {
            Stroke::new(1.5, tokens.accent_blue)
        } else {
            Stroke::new(1.0, tokens.card_border)
        },
        egui::StrokeKind::Inside,
    );

    let cols = compute_table_cols(r_rect);

    // 1. Signal Name (Left-aligned, automatically truncated if too long)
    ui.scope_builder(UiBuilder::new().max_rect(cols.sig), |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(sig_name)
                        .font(font_bold(12.0))
                        .color(tokens.text_main),
                )
                .truncate(),
            );
        });
    });

    // 2. Change Status Badge (Exact 86x22px centered in status column)
    let b_rect = egui::Rect::from_center_size(cols.status.center(), vec2(86.0, 22.0));
    draw_badge(ui, b_rect, sig_change, tokens, 9.5);

    // 3. Differing Properties Preview (Left-aligned, flexible width, truncated)
    ui.scope_builder(UiBuilder::new().max_rect(cols.diff), |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(fields_str)
                        .font(font_regular(11.0))
                        .color(tokens.text_muted),
                )
                .truncate(),
            );
        });
    });

    // 4. Action Button (Centered in action column)
    let btn_rect = egui::Rect::from_center_size(cols.action.center(), vec2(86.0, 24.0));
    let btn_resp = ui.interact(
        btn_rect,
        ui.scope_id().with(("inspect_btn", idx, sig_name)),
        Sense::click(),
    );
    if btn_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if btn_resp.clicked() {
        *signal_to_open = Some(sig_name.to_string());
    }

    let is_btn_active = is_hover || btn_resp.hovered();
    let btn_bg = if is_btn_active {
        tokens.accent_blue
    } else {
        Color32::TRANSPARENT
    };
    let btn_fg = if is_btn_active {
        Color32::WHITE
    } else {
        tokens.val_changed
    };

    ui.painter().rect(
        btn_rect,
        CornerRadius::same(4),
        btn_bg,
        Stroke::new(1.0, tokens.accent_blue),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        btn_rect.center(),
        Align2::CENTER_CENTER,
        "Inspect →",
        font_bold(10.0),
        btn_fg,
    );
}

/// Level 2: Displays the detailed property differences for a single selected signal
fn render_signal_level(
    ui: &mut Ui,
    msg_name: &str,
    sig_name: &str,
    state: &AppState,
    tokens: &Tokens,
    go_back: &mut bool,
) {
    // Find all differences for this specific signal
    let sig_diffs: Vec<&ComparisonResult> = state
        .results
        .iter()
        .filter(|r| r.message == msg_name && r.signal == sig_name)
        .collect();

    let sig_change = if sig_diffs
        .iter()
        .any(|d| d.field == "Exists" && d.dbc1.eq_ignore_ascii_case("no"))
    {
        ChangeKind::Added
    } else if sig_diffs
        .iter()
        .any(|d| d.field == "Exists" && d.dbc2.eq_ignore_ascii_case("no"))
    {
        ChangeKind::Removed
    } else if sig_diffs.is_empty() {
        // If not in results, check whether the signal exists in DBC2 (Added) or DBC1 (Removed)
        if state
            .file2_dbc
            .as_ref()
            .and_then(|d| d.messages.iter().find(|m| m.message_name() == msg_name))
            .and_then(|m| m.signals.iter().find(|s| s.name() == sig_name))
            .is_some()
        {
            ChangeKind::Added
        } else {
            ChangeKind::Removed
        }
    } else {
        ChangeKind::Modified
    };

    let (msg_id_str, _, _, _) = query_message_metadata(msg_name, state, 0);

    // 1. Breadcrumb & Context Navigation Banner
    egui::Frame::NONE
        .fill(tokens.card_bg)
        .stroke(Stroke::new(1.0, tokens.card_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            let row_h = 36.0;
            let (row_rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());

            // Back to Message Button (Left)
            let btn_w = 146.0;
            let btn_rect = egui::Rect::from_min_size(
                egui::pos2(row_rect.min.x, row_rect.center().y - 15.0),
                vec2(btn_w, 30.0),
            );
            let btn_resp = ui.interact(
                btn_rect,
                ui.scope_id().with("back_to_msg_btn"),
                Sense::click(),
            );
            if btn_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if btn_resp.clicked() {
                *go_back = true;
            }

            let btn_bg = if btn_resp.hovered() {
                tokens.surface_hover
            } else {
                tokens.btn_nav_bg
            };

            ui.painter().rect(
                btn_rect,
                CornerRadius::same(6),
                btn_bg,
                Stroke::new(1.0, tokens.btn_nav_border),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                btn_rect.center(),
                Align2::CENTER_CENTER,
                "◄  Back to Message",
                font_bold(11.0),
                tokens.btn_nav_fg,
            );

            // Divider
            let div_x = btn_rect.max.x + 12.0;
            ui.painter().line_segment(
                [
                    egui::pos2(div_x, row_rect.min.y + 4.0),
                    egui::pos2(div_x, row_rect.max.y - 4.0),
                ],
                Stroke::new(1.0, tokens.card_border),
            );

            // Status Badge Pill (Fixed 86x24px)
            let badge_x = div_x + 12.0;
            let s_rect = egui::Rect::from_min_size(
                egui::pos2(badge_x, row_rect.center().y - 12.0),
                vec2(86.0, 24.0),
            );
            draw_badge(ui, s_rect, sig_change, tokens, 10.0);

            // Signal Name + Parent Message Context (with generous spacing after badge)
            let text_x = s_rect.max.x + 22.0;
            let text_rect = egui::Rect::from_min_max(
                egui::pos2(text_x, row_rect.min.y + 1.0),
                egui::pos2(row_rect.max.x, row_rect.max.y),
            );

            let sig_label = format!("Signal: {}", sig_name);
            let ctx_text = if msg_id_str != "0x---" {
                format!("in {} ({})", msg_name, msg_id_str)
            } else {
                format!("in {}", msg_name)
            };

            ui.scope_builder(UiBuilder::new().max_rect(text_rect), |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 3.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&sig_label)
                                .font(font_bold(13.0))
                                .color(tokens.text_main),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&sig_label);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&ctx_text)
                                .font(font_regular(10.5))
                                .color(tokens.text_muted),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&ctx_text);
                });
            });
        });

    let display_cards: Vec<(String, String, String, String)> = match sig_change {
        ChangeKind::Added => {
            collect_single_dbc_signal_cards(state.file2_dbc.as_ref(), msg_name, sig_name, true)
        }
        ChangeKind::Removed => {
            collect_single_dbc_signal_cards(state.file1_dbc.as_ref(), msg_name, sig_name, false)
        }
        ChangeKind::Modified | ChangeKind::All => sig_diffs
            .iter()
            .map(|d| {
                let note = get_field_note(&d.field, classify_result(d)).to_string();
                (d.field.clone(), note, d.dbc1.clone(), d.dbc2.clone())
            })
            .collect(),
    };

    // 2. Section Title
    ui.label(
        egui::RichText::new(format!(
            "PROPERTY DIFFERENCES ({} FIELDS)",
            display_cards.len()
        ))
        .font(font_bold(10.0))
        .color(tokens.text_dim),
    );

    // 3. Side-by-Side Property Difference Cards (ScrollArea)
    egui::ScrollArea::vertical()
        .max_height(420.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 10.0);

            for (field, note, dbc1, dbc2) in &display_cards {
                render_field_diff_card(ui, field, note, dbc1, dbc2, sig_change, tokens);
            }
        });
}

fn render_field_diff_card(
    ui: &mut Ui,
    field_name: &str,
    note: &str,
    dbc1_val: &str,
    dbc2_val: &str,
    change: ChangeKind,
    tokens: &Tokens,
) {
    egui::Frame::NONE
        .fill(tokens.card_bg)
        .stroke(Stroke::new(1.0, tokens.card_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 8.0);

            // Card Header Row
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("Property: {}", field_name))
                        .font(font_bold(12.0))
                        .color(tokens.text_main),
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(note)
                            .font(font_regular(10.0))
                            .color(tokens.text_dim),
                    );
                });
            });

            // Side-by-Side Comparison Row
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                let available_w = ui.available_width();
                let arrow_w = 24.0;
                let box_width = ((available_w - arrow_w - 20.0) * 0.5).max(100.0);

                let line_count = dbc1_val
                    .lines()
                    .count()
                    .max(dbc2_val.lines().count())
                    .max(1);
                let box_h = if line_count <= 1 {
                    38.0
                } else {
                    (line_count as f32 * 16.0 + 26.0).min(180.0)
                };

                // Left: Base DBC 1 Box
                let val1_color = if dbc1_val.eq_ignore_ascii_case("no") || dbc1_val == "—" {
                    tokens.error_rose
                } else if change == ChangeKind::Removed {
                    tokens.warning_amber
                } else {
                    tokens.text_main
                };
                render_diff_value_box(
                    ui,
                    box_width,
                    box_h,
                    "DBC 1 (Base):",
                    dbc1_val,
                    tokens.input_bg,
                    Stroke::new(1.0, tokens.card_border),
                    tokens.text_muted,
                    font_regular(11.0),
                    val1_color,
                    line_count > 1,
                );

                // Center Arrow
                ui.allocate_ui_with_layout(
                    vec2(arrow_w, box_h),
                    Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        ui.label(
                            egui::RichText::new("→")
                                .font(font_bold(14.0))
                                .color(tokens.text_dim),
                        );
                    },
                );

                // Right: Target DBC 2 Box (Highlighted)
                let val2_color = if dbc2_val.eq_ignore_ascii_case("no") || dbc2_val == "—" {
                    tokens.error_rose
                } else if change == ChangeKind::Added {
                    tokens.success_green
                } else {
                    tokens.val_changed
                };
                render_diff_value_box(
                    ui,
                    box_width,
                    box_h,
                    "DBC 2 (Target):",
                    dbc2_val,
                    tokens.val_changed_bg,
                    Stroke::new(1.5, tokens.val_changed_border),
                    tokens.val_changed,
                    font_medium(11.0),
                    val2_color,
                    line_count > 1,
                );
            });
        });
}

fn render_diff_value_box(
    ui: &mut Ui,
    box_width: f32,
    box_height: f32,
    side_label: &str,
    value_text: &str,
    bg_fill: Color32,
    border_stroke: Stroke,
    label_color: Color32,
    label_font: egui::FontId,
    value_color: Color32,
    multiline: bool,
) {
    let (rect, resp) = ui.allocate_exact_size(vec2(box_width, box_height), Sense::hover());
    ui.painter().rect(
        rect,
        CornerRadius::same(6),
        bg_fill,
        border_stroke,
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink2(vec2(12.0, 6.0));
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        if multiline {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 4.0);
                ui.label(
                    egui::RichText::new(side_label)
                        .font(label_font)
                        .color(label_color),
                );
                ui.label(
                    egui::RichText::new(value_text)
                        .font(font_bold(11.5))
                        .color(value_color),
                );
            });
        } else {
            ui.horizontal_centered(|ui| {
                ui.label(
                    egui::RichText::new(side_label)
                        .font(label_font)
                        .color(label_color),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(value_text)
                                .font(font_bold(12.0))
                                .color(value_color),
                        )
                        .truncate(),
                    );
                });
            });
        }
    });

    if value_text.len() > 24 || multiline {
        resp.on_hover_text(value_text);
    }
}

fn get_field_note(field: &str, change: ChangeKind) -> &'static str {
    match field {
        "Factor" => "Scaling Factor",
        "Offset" => "Physical Offset",
        "Minimum" | "Min Value" => "Lower Limit",
        "Maximum" | "Max Value" => "Upper Limit",
        "Physical Range" => "Min / Max Range",
        "StartBit" | "Start Bit" | "Start Bit (Raw)" | "Start Bit (Vector)" => "Bit Position",
        "Length" => "Bit Width",
        "ByteOrder" | "Byte Order" => "Endianness",
        "ValueType" | "Value Type" => "Data Encoding",
        "Unit" => "Engineering Unit",
        "Receivers" => "Receiver Nodes",
        "InitialValue" | "Initial Value" => "Default State",
        "Multiplexer" => "MUX Configuration",
        "DLC" => "Frame Length",
        "CycleTime" | "Cycle Time" => "Transmission Period",
        "Transmitter" => "Source Node",
        "Exists" => match change {
            ChangeKind::Added => "Present in Target DBC only",
            ChangeKind::Removed => "Present in Base DBC only",
            _ => "Existence difference",
        },
        _ => "Property difference",
    }
}

fn collect_single_dbc_signal_cards(
    dbc_opt: Option<&rs_dbc::Dbc>,
    msg_name: &str,
    sig_name: &str,
    is_added: bool,
) -> Vec<(String, String, String, String)> {
    let mut cards = vec![if is_added {
        (
            "Exists".to_string(),
            "Present in Target DBC only".to_string(),
            "No".to_string(),
            "Yes".to_string(),
        )
    } else {
        (
            "Exists".to_string(),
            "Present in Base DBC only".to_string(),
            "Yes".to_string(),
            "No".to_string(),
        )
    }];

    let Some(s) = dbc_opt
        .and_then(|dbc| dbc.messages.iter().find(|m| m.message_name() == msg_name))
        .and_then(|m| m.signals.iter().find(|s| s.name() == sig_name))
    else {
        return cards;
    };

    let unit_str = if s.unit().trim().is_empty() {
        "No Unit".to_string()
    } else {
        s.unit().to_string()
    };

    let props = [
        (
            "Start Bit (Vector)",
            "Bit Position",
            s.vector_start_bit().to_string(),
        ),
        ("Length", "Bit Width", format!("{} bits", s.signal_size())),
        ("Byte Order", "Endianness", format!("{:?}", s.byte_order())),
        (
            "Value Type",
            "Data Encoding",
            format!("{:?}", s.value_type()),
        ),
        ("Factor", "Scaling Factor", s.factor().to_string()),
        ("Offset", "Physical Offset", s.offset().to_string()),
        (
            "Physical Range",
            "Min / Max",
            format!("[{}, {}]", s.min(), s.max()),
        ),
        ("Unit", "Engineering Unit", unit_str),
        (
            "Receivers",
            "Receiver Nodes",
            format_receivers(s.receivers()),
        ),
    ];

    for (field, note, val) in props {
        let (left, right) = if is_added {
            ("—".to_string(), val)
        } else {
            (val, "—".to_string())
        };
        cards.push((field.to_string(), note.to_string(), left, right));
    }

    cards
}

fn query_message_metadata(
    msg_name: &str,
    state: &AppState,
    fallback_sig_count: usize,
) -> (String, String, String, usize) {
    for dbc in [&state.file1_dbc, &state.file2_dbc].into_iter().flatten() {
        if let Some(m) = dbc.messages.iter().find(|m| m.message_name() == msg_name) {
            return (
                format!("0x{:X}", m.message_id().0),
                format!("{} Bytes", m.message_size()),
                m.transmitter().to_string(),
                m.signals.len(),
            );
        }
    }

    (
        "0x---".to_string(),
        "8 Bytes".to_string(),
        "ECM".to_string(),
        fallback_sig_count,
    )
}
