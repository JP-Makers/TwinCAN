use egui::{vec2, CentralPanel, Context, Frame, Margin, Ui};
use std::sync::Arc;

use crate::dialogs::detail_inspector;
use crate::panels::{file_cards, header, results_table, status_bar, toolbar};
use crate::state::AppState;
use crate::theme::{configure_visuals, ThemeKind, ThemePreference, Tokens};

pub struct TwinCanApp {
    pub state: AppState,
}

impl TwinCanApp {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Self::configure_fonts(&cc.egui_ctx);
        cc.egui_ctx.style_mut_of(egui::Theme::Dark, |s| s.interaction.selectable_labels = false);
        cc.egui_ctx.style_mut_of(egui::Theme::Light, |s| s.interaction.selectable_labels = false);

        let mut app = Self {
            state: AppState::default(),
        };

        // Load CLI flags and DBC files passed as arguments
        let args: Vec<String> = std::env::args().collect();
        let mut dbc_files = Vec::new();
        let mut inspect_msg: Option<String> = None;
        let mut inspect_sig: Option<String> = None;
        let mut skip_next = false;

        for (i, arg) in args.iter().enumerate().skip(1) {
            if skip_next {
                skip_next = false;
                continue;
            }
            if arg == "--light" || arg == "-l" {
                app.state.theme_pref = ThemePreference::Light;
            } else if arg == "--dark" || arg == "-d" {
                app.state.theme_pref = ThemePreference::Dark;
            } else if arg == "--inspect-message" {
                if let Some(val) = args.get(i + 1) {
                    inspect_msg = Some(val.clone());
                    skip_next = true;
                }
            } else if arg == "--inspect-signal" {
                if let Some(val) = args.get(i + 1) {
                    inspect_sig = Some(val.clone());
                    skip_next = true;
                }
            } else if !arg.starts_with("--") {
                dbc_files.push(arg.clone());
            }
        }

        if !dbc_files.is_empty() {
            let p1 = std::path::PathBuf::from(&dbc_files[0]);
            if p1.exists() {
                app.state.load_file1(p1);
            }
        }
        if dbc_files.len() >= 2 {
            let p2 = std::path::PathBuf::from(&dbc_files[1]);
            if p2.exists() {
                app.state.load_file2(p2);
            }
        }
        if app.state.file1_dbc.is_some() && app.state.file2_dbc.is_some() {
            app.state.run_comparison();
        }

        if let Some(msg) = inspect_msg {
            app.state.open_message_inspector(&msg);
            if let Some(sig) = inspect_sig {
                app.state.open_signal_inspector(&sig);
            }
        }

        app
    }

    fn configure_fonts(ctx: &Context) {
        let mut fonts = egui::FontDefinitions::default();

        fonts.font_data.insert(
            "Inter-Regular".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../../../assets/fonts/Inter-Regular.ttf"
            ))),
        );
        fonts.font_data.insert(
            "Inter-Medium".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../../../assets/fonts/Inter-Medium.ttf"
            ))),
        );
        fonts.font_data.insert(
            "Inter-SemiBold".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../../../assets/fonts/Inter-SemiBold.ttf"
            ))),
        );
        fonts.font_data.insert(
            "JetBrainsMono-Regular".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../../../assets/fonts/JetBrainsMono-Regular.ttf"
            ))),
        );

        if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            prop.insert(0, "Inter-Regular".to_owned());
            prop.push("JetBrainsMono-Regular".to_owned());
        }

        fonts.families.insert(
            egui::FontFamily::Name("Bold".into()),
            vec![
                "Inter-SemiBold".to_owned(),
                "Inter-Regular".to_owned(),
                "JetBrainsMono-Regular".to_owned(),
            ],
        );
        fonts.families.insert(
            egui::FontFamily::Name("Medium".into()),
            vec![
                "Inter-Medium".to_owned(),
                "Inter-Regular".to_owned(),
                "JetBrainsMono-Regular".to_owned(),
            ],
        );

        if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            mono.insert(0, "JetBrainsMono-Regular".to_owned());
        }

        ctx.set_fonts(fonts);
    }
}

impl eframe::App for TwinCanApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Keyboard Shortcuts
        if ctx.input_mut(|i| i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::T))) {
            self.state.theme_pref = match self.state.theme_pref {
                ThemePreference::Dark => ThemePreference::Light,
                ThemePreference::Light => ThemePreference::Dark,
                ThemePreference::System => ThemePreference::Light,
            };
        }

        if ctx.input_mut(|i| i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::Enter))) {
            self.state.run_comparison();
        }

        if ctx.input_mut(|i| i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::E))) {
            self.state.prompt_export_xlsx();
        }

        // Determine active theme
        let mut current_kind = resolve_theme_kind(&ctx, self.state.theme_pref);

        let mut tokens = Tokens::for_kind(current_kind);
        ui.style_mut().interaction.selectable_labels = false;
        let visuals = configure_visuals(&ctx, current_kind, &tokens);
        *ui.visuals_mut() = visuals;

        // Main Desktop Window (1280x860, padding: 16, gap: 12, bottom: 6)
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(tokens.bg_window)
                    .inner_margin(Margin {
                        left: 16,
                        right: 16,
                        top: 16,
                        bottom: 6,
                    }),
            )
            .show(ui, |ui| {
                let avail = ui.available_rect_before_wrap();
                let x = avail.min.x;
                let w = avail.width();

                // 1. Header Bar (height: 56, y = 16..72)
                let header_rect = egui::Rect::from_min_size(egui::pos2(x, avail.min.y), vec2(w, 56.0));
                let mut theme_toggled = false;
                ui.scope_builder(egui::UiBuilder::new().max_rect(header_rect), |ui| {
                    theme_toggled = header::render(ui, &mut self.state, &tokens, current_kind);
                });

                if theme_toggled {
                    current_kind = resolve_theme_kind(&ctx, self.state.theme_pref);
                    tokens = Tokens::for_kind(current_kind);
                    let new_visuals = configure_visuals(&ctx, current_kind, &tokens);
                    *ui.visuals_mut() = new_visuals;
                    ctx.request_repaint();
                }

                // 2. File Selection Cards (height: 78, y = 84..162, gap: 12)
                let files_rect = egui::Rect::from_min_size(egui::pos2(x, header_rect.max.y + 12.0), vec2(w, 78.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(files_rect), |ui| {
                    file_cards::render(ui, &mut self.state, &tokens);
                });

                // 3. Toolbar (height: 48, y = 174..222, gap: 12)
                let toolbar_rect = egui::Rect::from_min_size(egui::pos2(x, files_rect.max.y + 12.0), vec2(w, 48.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(toolbar_rect), |ui| {
                    toolbar::render(ui, &mut self.state, &tokens);
                });

                // 5. Status Bar Footer (height: 28, y = 826..854)
                let status_height = 28.0;
                let status_y = (avail.max.y - status_height).max(toolbar_rect.max.y + 12.0 + 80.0);
                let status_rect = egui::Rect::from_min_size(egui::pos2(x, status_y), vec2(w, status_height));

                // 4. Results Data Table (fills space between Toolbar and Status Bar: y = 234..814, height: 580, gap: 12)
                let table_top = toolbar_rect.max.y + 12.0;
                let table_height = (status_rect.min.y - 12.0 - table_top).max(80.0);
                let table_rect = egui::Rect::from_min_size(egui::pos2(x, table_top), vec2(w, table_height));
                ui.scope_builder(egui::UiBuilder::new().max_rect(table_rect), |ui| {
                    results_table::render(ui, &mut self.state, &tokens);
                });

                ui.scope_builder(egui::UiBuilder::new().max_rect(status_rect), |ui| {
                    status_bar::render(ui, &self.state, &tokens);
                });
            });

        // Modals / Inspector
        detail_inspector::render(&ctx, &mut self.state, &tokens);
    }
}

fn resolve_theme_kind(ctx: &Context, pref: ThemePreference) -> ThemeKind {
    match pref {
        ThemePreference::Dark => ThemeKind::Dark,
        ThemePreference::Light => ThemeKind::Light,
        ThemePreference::System => {
            if ctx.system_theme() == Some(egui::Theme::Light) {
                ThemeKind::Light
            } else {
                ThemeKind::Dark
            }
        }
    }
}
