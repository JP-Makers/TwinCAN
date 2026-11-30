use egui::{vec2, Align, Layout, Ui};

use crate::state::AppState;
use crate::theme::{font_bold, font_regular, Tokens};

pub fn render(ui: &mut Ui, state: &AppState, tokens: &Tokens) {
    let status_height = 28.0;

    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), status_height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add_space(8.0);

            // Left status text
            let status_color = if state.status_is_error {
                tokens.error_rose
            } else if state.status_message.starts_with("✓") {
                tokens.success_green
            } else {
                tokens.text_muted
            };

            ui.label(
                egui::RichText::new(&state.status_message)
                    .font(font_bold(11.0))
                    .color(status_color),
            );

            // Right info text
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);

                let info_str = format!(
                    "Showing {} of {} differences  •  Double-click row to open side-by-side Inspector",
                    state.filtered_indices.len(),
                    state.results.len()
                );

                ui.label(
                    egui::RichText::new(info_str)
                        .font(font_regular(10.0))
                        .color(tokens.text_dim),
                );
            });
        },
    );
}
