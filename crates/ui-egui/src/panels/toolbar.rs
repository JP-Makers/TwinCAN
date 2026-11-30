use egui::{
    pos2, vec2, Align2, Area, Color32, CornerRadius, Frame, Order,
    Rect, Sense, Stroke, Ui, UiBuilder,
};

use crate::icons;
use crate::state::{AppState, TypeFilter};
use crate::theme::{font_bold, font_regular, Tokens};

pub fn render(ui: &mut Ui, state: &mut AppState, tokens: &Tokens) {
    let toolbar_height = 48.0;
    let available_width = ui.available_width();

    // Explicitly allocate exact height 48.0 so parent layout does not overlap next widget
    let (outer_rect, _) = ui.allocate_exact_size(vec2(available_width, toolbar_height), Sense::hover());

    // Draw background card
    ui.painter().rect(
        outer_rect,
        CornerRadius::same(8),
        tokens.card_bg,
        Stroke::new(1.0, tokens.card_border),
        egui::StrokeKind::Inside,
    );

    // Left-aligned filter controls
    let item_y = outer_rect.min.y + 8.0;
    let item_h = 32.0;

    // 1. Search Box (260px fixed width)
    let search_width = 260.0;
    let s_rect = Rect::from_min_size(pos2(outer_rect.min.x + 12.0, item_y), vec2(search_width, item_h));

    // 2. Type Filter (116px width, exactly 10px gap: x = 282..398)
    let t_rect = Rect::from_min_size(pos2(s_rect.max.x + 10.0, item_y), vec2(116.0, item_h));

    // 3. Category Filter (142px width, exactly 10px gap: x = 408..550)
    let c_rect = Rect::from_min_size(pos2(t_rect.max.x + 10.0, item_y), vec2(142.0, item_h));

    // 4. Reset Button (68px width, exactly 10px gap: x = 560..628)
    let r_rect = Rect::from_min_size(pos2(c_rect.max.x + 10.0, item_y), vec2(68.0, item_h));

    // --- Render 1: Search Box ---
    ui.painter().rect(
        s_rect,
        CornerRadius::same(6),
        tokens.input_bg,
        Stroke::new(1.0, tokens.card_border),
        egui::StrokeKind::Inside,
    );

    let icon_rect = Rect::from_center_size(pos2(s_rect.min.x + 18.0, s_rect.center().y), vec2(14.0, 14.0));
    ui.scope_builder(UiBuilder::new().max_rect(icon_rect), |ui| {
        ui.add(icons::icon_search().fit_to_exact_size(vec2(14.0, 14.0)));
    });

    let has_query = !state.search_query.is_empty();
    let text_right = if has_query { s_rect.max.x - 24.0 } else { s_rect.max.x - 8.0 };
    let text_rect = Rect::from_min_max(pos2(s_rect.min.x + 30.0, s_rect.min.y + 3.0), pos2(text_right, s_rect.max.y + 3.0));

    ui.scope_builder(UiBuilder::new().max_rect(text_rect), |ui| {
        ui.visuals_mut().override_text_color = Some(tokens.text_main);
        ui.horizontal_centered(|ui| {
            let text_edit = egui::TextEdit::singleline(&mut state.search_query)
                .hint_text(
                    egui::RichText::new("Search message, signal, property...")
                        .font(font_regular(11.0))
                        .color(tokens.text_dim),
                )
                .font(font_regular(11.0))
                .text_color(tokens.text_main)
                .frame(egui::Frame::NONE)
                .desired_width(text_rect.width());

            let resp = ui.add(text_edit);
            if resp.changed() {
                state.update_filter();
            }
        });
    });

    if has_query {
        let clear_rect = Rect::from_center_size(pos2(s_rect.max.x - 14.0, s_rect.center().y), vec2(16.0, 16.0));
        let clear_resp = ui.interact(clear_rect, ui.scope_id().with("clear_search_btn"), Sense::click());
        if clear_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.painter().text(
            clear_rect.center(),
            Align2::CENTER_CENTER,
            "×",
            font_bold(12.0),
            tokens.text_dim,
        );
        if clear_resp.clicked() {
            state.search_query.clear();
            state.update_filter();
        }
    }

    // --- Render 2: Type Filter Dropdown ---
    let type_text = state.type_filter.label();

    let t_resp = ui.interact(t_rect, ui.scope_id().with("type_filter_btn"), Sense::click());
    let t_hover = t_resp.hovered();

    ui.painter().rect(
        t_rect,
        CornerRadius::same(6),
        tokens.surface_hover,
        Stroke::new(
            1.0,
            if state.type_dropdown_open || t_hover { tokens.accent_blue } else { tokens.card_border },
        ),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        t_rect.left_center() + vec2(10.0, 0.0),
        Align2::LEFT_CENTER,
        type_text,
        font_regular(11.0),
        tokens.text_main,
    );
    if t_hover || state.type_dropdown_open {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if t_resp.clicked() {
        state.type_dropdown_open = !state.type_dropdown_open;
        state.cat_dropdown_open = false;
    }

    // Type dropdown popup body
    if state.type_dropdown_open {
        let popup_pos = t_rect.left_bottom() + vec2(0.0, 2.0);
        let popup_width = 140.0;
        let popup_height = 3.0 * 28.0 + 8.0;
        let popup_rect = Rect::from_min_size(popup_pos, vec2(popup_width, popup_height));
        let cur_type = state.type_filter;
        let mut new_type: Option<TypeFilter> = None;

        Area::new(ui.scope_id().with("type_filter_popup_area"))
            .order(Order::Foreground)
            .fixed_pos(popup_pos)
            .show(ui.ctx(), |ui| {
                Frame::NONE
                    .fill(tokens.card_bg)
                    .stroke(Stroke::new(1.0, tokens.card_border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        ui.set_min_width(popup_width - 8.0);
                        ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                        for (variant, label) in [
                            (TypeFilter::All, "All Types"),
                            (TypeFilter::Message, "Message"),
                            (TypeFilter::Signal, "Signal"),
                        ] {
                            let is_sel = cur_type == variant;
                            let (item_rect, item_resp) = ui
                                .allocate_exact_size(vec2(popup_width - 8.0, 28.0), Sense::click());
                            if item_resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            let item_bg = if is_sel {
                                tokens.row_selected
                            } else if item_resp.hovered() {
                                tokens.surface_hover
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter()
                                .rect_filled(item_rect, CornerRadius::same(4), item_bg);
                            ui.painter().text(
                                item_rect.left_center() + vec2(8.0, 0.0),
                                Align2::LEFT_CENTER,
                                label,
                                font_regular(11.0),
                                if is_sel { tokens.accent_blue } else { tokens.text_main },
                            );
                            if item_resp.clicked() {
                                new_type = Some(variant);
                            }
                        }
                    });
            });

        if let Some(v) = new_type {
            state.type_filter = v;
            state.update_filter();
            state.type_dropdown_open = false;
        } else if ui.input(|i| i.pointer.any_click()) {
            if let Some(click_pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !t_rect.contains(click_pos) && !popup_rect.contains(click_pos) {
                    state.type_dropdown_open = false;
                }
            }
        }
    }

    // --- Render 3: Category Filter Dropdown ---
    let categories = state.available_categories();
    let cat_label = if state.category_filter == "All Fields" {
        "Category: All Fields \u{25BC}".to_string()
    } else if state.category_filter.len() > 14 {
        format!("Category: {}... \u{25BC}", &state.category_filter[..11])
    } else {
        format!("Category: {} \u{25BC}", state.category_filter)
    };

    let c_resp = ui.interact(c_rect, ui.scope_id().with("category_filter_btn"), Sense::click());
    let c_hover = c_resp.hovered();

    ui.painter().rect(
        c_rect,
        CornerRadius::same(6),
        tokens.surface_hover,
        Stroke::new(
            1.0,
            if state.cat_dropdown_open || c_hover { tokens.accent_blue } else { tokens.card_border },
        ),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        c_rect.left_center() + vec2(10.0, 0.0),
        Align2::LEFT_CENTER,
        &cat_label,
        font_regular(11.0),
        tokens.text_main,
    );
    if c_hover || state.cat_dropdown_open {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if c_resp.clicked() {
        state.cat_dropdown_open = !state.cat_dropdown_open;
        state.type_dropdown_open = false;
    }

    // Category dropdown popup body
    if state.cat_dropdown_open {
        let popup_pos = c_rect.left_bottom() + vec2(0.0, 2.0);
        let popup_width = 170.0;
        let cats_clone = categories.clone();
        let cur_cat = state.category_filter.clone();
        let scroll_h = (cats_clone.len() as f32 * 28.0 + 8.0).min(228.0);
        let popup_rect = Rect::from_min_size(popup_pos, vec2(popup_width, scroll_h));
        let mut new_cat: Option<String> = None;

        Area::new(ui.scope_id().with("category_filter_popup_area"))
            .order(Order::Foreground)
            .fixed_pos(popup_pos)
            .show(ui.ctx(), |ui| {
                Frame::NONE
                    .fill(tokens.card_bg)
                    .stroke(Stroke::new(1.0, tokens.card_border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        ui.set_min_width(popup_width - 8.0);
                        egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                            for cat in &cats_clone {
                                let is_sel = *cat == cur_cat;
                                let (item_rect, item_resp) = ui.allocate_exact_size(
                                    vec2(popup_width - 16.0, 28.0),
                                    Sense::click(),
                                );
                                if item_resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                let item_bg = if is_sel {
                                    tokens.row_selected
                                } else if item_resp.hovered() {
                                    tokens.surface_hover
                                } else {
                                    Color32::TRANSPARENT
                                };
                                ui.painter()
                                    .rect_filled(item_rect, CornerRadius::same(4), item_bg);
                                ui.painter().text(
                                    item_rect.left_center() + vec2(8.0, 0.0),
                                    Align2::LEFT_CENTER,
                                    cat.as_str(),
                                    font_regular(11.0),
                                    if is_sel { tokens.accent_blue } else { tokens.text_main },
                                );
                                if item_resp.clicked() {
                                    new_cat = Some(cat.clone());
                                }
                            }
                        });
                    });
            });

        if let Some(cat) = new_cat {
            state.category_filter = cat;
            state.update_filter();
            state.cat_dropdown_open = false;
        } else if ui.input(|i| i.pointer.any_click()) {
            if let Some(click_pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !c_rect.contains(click_pos) && !popup_rect.contains(click_pos) {
                    state.cat_dropdown_open = false;
                }
            }
        }
    }

    // --- Render 4: Reset Button ---
    let r_resp = ui.interact(r_rect, ui.scope_id().with("reset_btn"), Sense::click());
    let r_hover = r_resp.hovered();
    ui.painter().rect(
        r_rect,
        CornerRadius::same(6),
        tokens.surface_hover,
        Stroke::new(
            1.0,
            if r_hover { tokens.accent_blue } else { tokens.card_border },
        ),
        egui::StrokeKind::Inside,
    );

    ui.painter().text(
        r_rect.center(),
        Align2::CENTER_CENTER,
        "\u{21BA} Reset",
        font_regular(11.0),
        tokens.text_main,
    );

    if r_hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r_resp.clicked() {
        state.reset_filters();
    }

    // Right Action CTAs (positioned from right margin 12, height 34)
    let cta_y = outer_rect.center().y - 17.0;

    // Export XLSX CTA: width 118, height 34
    let exp_width = 118.0;
    let exp_x = outer_rect.max.x - 12.0 - exp_width;
    let exp_rect = Rect::from_min_size(pos2(exp_x, cta_y), vec2(exp_width, 34.0));
    let exp_resp = ui.interact(exp_rect, ui.scope_id().with("export_xlsx_btn"), Sense::click());

    let has_results = !state.results.is_empty();
    let exp_hover = exp_resp.hovered() && has_results;
    let exp_bg = if !has_results {
        tokens.surface_hover
    } else if exp_hover {
        Color32::from_rgb(
            (tokens.btn_export_bg.r() as f32 * 1.15).min(255.0) as u8,
            (tokens.btn_export_bg.g() as f32 * 1.15).min(255.0) as u8,
            (tokens.btn_export_bg.b() as f32 * 1.15).min(255.0) as u8,
        )
    } else {
        tokens.btn_export_bg
    };

    ui.painter().rect(
        exp_rect,
        CornerRadius::same(6),
        exp_bg,
        Stroke::NONE,
        egui::StrokeKind::Inside,
    );

    ui.scope_builder(
        UiBuilder::new().max_rect(exp_rect.shrink2(vec2(10.0, 4.0))),
        |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                ui.add(icons::icon_spreadsheet().fit_to_exact_size(vec2(15.0, 15.0)));
                ui.label(
                    egui::RichText::new("Export XLSX")
                        .font(font_bold(12.0))
                        .color(if has_results { Color32::WHITE } else { tokens.text_dim }),
                );
            });
        },
    );

    if exp_hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if exp_resp.clicked() && has_results {
        state.prompt_export_xlsx();
    }

    // Compare Files CTA: width 126, height 34, gap 10 to export
    let cmp_width = 126.0;
    let cmp_x = exp_x - 10.0 - cmp_width;
    let cmp_rect = Rect::from_min_size(pos2(cmp_x, cta_y), vec2(cmp_width, 34.0));
    let cmp_resp = ui.interact(cmp_rect, ui.scope_id().with("compare_files_btn"), Sense::click());

    let can_compare = state.file1_dbc.is_some() && state.file2_dbc.is_some();
    let cmp_hover = cmp_resp.hovered() && can_compare;
    let cmp_bg = if !can_compare {
        tokens.surface_hover
    } else if cmp_hover {
        Color32::from_rgb(
            (tokens.accent_blue.r() as f32 * 1.15).min(255.0) as u8,
            (tokens.accent_blue.g() as f32 * 1.15).min(255.0) as u8,
            (tokens.accent_blue.b() as f32 * 1.15).min(255.0) as u8,
        )
    } else {
        tokens.accent_blue
    };

    ui.painter().rect(
        cmp_rect,
        CornerRadius::same(6),
        cmp_bg,
        Stroke::NONE,
        egui::StrokeKind::Inside,
    );

    ui.scope_builder(
        UiBuilder::new().max_rect(cmp_rect.shrink2(vec2(10.0, 4.0))),
        |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                ui.add(icons::icon_compare().fit_to_exact_size(vec2(15.0, 15.0)));
                ui.label(
                    egui::RichText::new("Compare Files")
                        .font(font_bold(12.0))
                        .color(if can_compare { Color32::WHITE } else { tokens.text_dim }),
                );
            });
        },
    );

    if cmp_hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if cmp_resp.clicked() {
        state.run_comparison();
    }
}
