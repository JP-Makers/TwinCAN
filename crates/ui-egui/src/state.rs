use std::path::{Path, PathBuf};
use twincan_engine::{compare_dbc_files, export_comparison_to_xlsx, load_dbc, ComparisonResult};

use crate::theme::ThemePreference;

#[derive(Clone, Debug)]
pub struct FileMetadata {
    pub path: PathBuf,
    pub file_size_bytes: u64,
    pub message_count: usize,
    pub signal_count: usize,
}

impl FileMetadata {
    pub fn summary(&self) -> String {
        let size_kb = (self.file_size_bytes as f64) / 1024.0;
        format!(
            "{:.1} KB  •  {} Messages  •  {} Signals",
            size_kb, self.message_count, self.signal_count
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ChangeKind {
    #[default]
    All,
    Modified,
    Added,
    Removed,
}

impl ChangeKind {
    pub fn badge_label(&self) -> &'static str {
        match self {
            ChangeKind::All => "All Changes",
            ChangeKind::Modified => "● Modified",
            ChangeKind::Added => "+ Added",
            ChangeKind::Removed => "- Removed",
        }
    }
}

pub fn classify_result(res: &ComparisonResult) -> ChangeKind {
    if res.field == "Exists" {
        if res.dbc1.eq_ignore_ascii_case("no") && res.dbc2.eq_ignore_ascii_case("yes") {
            ChangeKind::Added
        } else if res.dbc1.eq_ignore_ascii_case("yes") && res.dbc2.eq_ignore_ascii_case("no") {
            ChangeKind::Removed
        } else {
            ChangeKind::Modified
        }
    } else {
        ChangeKind::Modified
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TypeFilter {
    #[default]
    All,
    Message,
    Signal,
}

impl TypeFilter {
    pub fn label(&self) -> &'static str {
        match self {
            TypeFilter::All => "Type: All Types ▼",
            TypeFilter::Message => "Type: Message ▼",
            TypeFilter::Signal => "Type: Signal ▼",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortColumn {
    Change,
    Type,
    Message,
    Signal,
    Field,
    Dbc1,
    Dbc2,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DiffCounts {
    pub total: usize,
    pub modified: usize,
    pub added: usize,
    pub removed: usize,
}

pub struct AppState {
    pub theme_pref: ThemePreference,

    pub file1_path: Option<PathBuf>,
    pub file2_path: Option<PathBuf>,
    pub file1_meta: Option<FileMetadata>,
    pub file2_meta: Option<FileMetadata>,
    pub file1_dbc: Option<rs_dbc::Dbc>,
    pub file2_dbc: Option<rs_dbc::Dbc>,

    pub results: Vec<ComparisonResult>,
    pub filtered_indices: Vec<usize>,
    pub counts: DiffCounts,

    pub search_query: String,
    pub change_filter: ChangeKind,
    pub type_filter: TypeFilter,
    pub category_filter: String,

    pub type_dropdown_open: bool,
    pub cat_dropdown_open: bool,

    pub sort_column: Option<SortColumn>,
    pub sort_ascending: bool,

    pub selected_row: Option<usize>,
    pub inspector_message: Option<String>,
    pub inspector_signal: Option<String>,

    pub status_message: String,
    pub status_is_error: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            theme_pref: ThemePreference::Dark,
            file1_path: None,
            file2_path: None,
            file1_meta: None,
            file2_meta: None,
            file1_dbc: None,
            file2_dbc: None,
            results: Vec::new(),
            filtered_indices: Vec::new(),
            counts: DiffCounts::default(),
            search_query: String::new(),
            change_filter: ChangeKind::All,
            type_filter: TypeFilter::All,
            category_filter: "All Fields".to_string(),
            type_dropdown_open: false,
            cat_dropdown_open: false,
            sort_column: None,
            sort_ascending: true,
            selected_row: None,
            inspector_message: None,
            inspector_signal: None,
            status_message: "Ready. Select Base and Target DBC files to compare.".to_string(),
            status_is_error: false,
        }
    }
}

impl AppState {
    pub fn load_file1(&mut self, path: PathBuf) {
        self.load_dbc_file(path, true);
    }

    pub fn load_file2(&mut self, path: PathBuf) {
        self.load_dbc_file(path, false);
    }

    fn load_dbc_file(&mut self, path: PathBuf, is_base: bool) {
        let label = if is_base { "Base" } else { "Target" };
        let path_str = path.to_string_lossy().to_string();
        match load_dbc(&path_str) {
            Ok(dbc) => {
                let file_size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let message_count = dbc.messages.len();
                let signal_count = dbc.messages.iter().map(|m| m.signals.len()).sum();

                let meta = Some(FileMetadata {
                    path: path.clone(),
                    file_size_bytes,
                    message_count,
                    signal_count,
                });

                if is_base {
                    self.file1_meta = meta;
                    self.file1_path = Some(path);
                    self.file1_dbc = Some(dbc);
                } else {
                    self.file2_meta = meta;
                    self.file2_path = Some(path);
                    self.file2_dbc = Some(dbc);
                }

                if self.file1_dbc.is_some() && self.file2_dbc.is_some() {
                    self.status_message =
                        "Files loaded. Click 'Compare Files' or press Ctrl+Enter.".to_string();
                } else {
                    self.status_message = format!("Loaded {label} DBC: {path_str}");
                }
                self.status_is_error = false;
            }
            Err(e) => {
                self.status_message = format!("Failed to load {label} DBC: {e}");
                self.status_is_error = true;
            }
        }
    }

    pub fn run_comparison(&mut self) {
        let (dbc1, dbc2) = match (&self.file1_dbc, &self.file2_dbc) {
            (Some(d1), Some(d2)) => (d1, d2),
            _ => {
                self.status_message = "Please select both Base and Target DBC files first.".to_string();
                self.status_is_error = true;
                return;
            }
        };

        match compare_dbc_files(dbc1, dbc2) {
            Ok(diffs) => {
                let mut modified = 0;
                let mut added = 0;
                let mut removed = 0;

                for d in &diffs {
                    match classify_result(d) {
                        ChangeKind::Modified => modified += 1,
                        ChangeKind::Added => added += 1,
                        ChangeKind::Removed => removed += 1,
                        ChangeKind::All => {}
                    }
                }

                self.counts = DiffCounts {
                    total: diffs.len(),
                    modified,
                    added,
                    removed,
                };
                self.results = diffs;
                self.selected_row = Some(0);
                self.update_filter();

                self.status_message = format!(
                    "✓ Comparison complete. {} differences identified.",
                    self.counts.total
                );
                self.status_is_error = false;
            }
            Err(e) => {
                self.status_message = format!("Comparison failed: {}", e);
                self.status_is_error = true;
            }
        }
    }

    pub fn update_filter(&mut self) {
        let query = self.search_query.trim().to_lowercase();
        let change_filter = self.change_filter;
        let type_filter = self.type_filter;
        let category_filter = &self.category_filter;

        let mut indices: Vec<usize> = self
            .results
            .iter()
            .enumerate()
            .filter(|(_, res)| {
                // Change filter
                if change_filter != ChangeKind::All && classify_result(res) != change_filter {
                    return false;
                }

                // Type filter
                match type_filter {
                    TypeFilter::All => {}
                    TypeFilter::Message => {
                        if !res.result_type.eq_ignore_ascii_case("message") {
                            return false;
                        }
                    }
                    TypeFilter::Signal => {
                        if !res.result_type.eq_ignore_ascii_case("signal") {
                            return false;
                        }
                    }
                }

                // Category filter
                if category_filter != "All Fields" && &res.field != category_filter {
                    return false;
                }

                // Search query
                if !query.is_empty() {
                    let in_msg = res.message.to_lowercase().contains(&query);
                    let in_sig = res.signal.to_lowercase().contains(&query);
                    let in_fld = res.field.to_lowercase().contains(&query);
                    let in_dbc1 = res.dbc1.to_lowercase().contains(&query);
                    let in_dbc2 = res.dbc2.to_lowercase().contains(&query);
                    if !in_msg && !in_sig && !in_fld && !in_dbc1 && !in_dbc2 {
                        return false;
                    }
                }

                true
            })
            .map(|(idx, _)| idx)
            .collect();

        // Sort if active
        if let Some(col) = self.sort_column {
            let asc = self.sort_ascending;
            let results = &self.results;
            indices.sort_by(|&a, &b| {
                let ra = &results[a];
                let rb = &results[b];
                let cmp = match col {
                    SortColumn::Change => {
                        classify_result(ra).badge_label().cmp(classify_result(rb).badge_label())
                    }
                    SortColumn::Type => ra.result_type.cmp(&rb.result_type),
                    SortColumn::Message => ra.message.cmp(&rb.message),
                    SortColumn::Signal => ra.signal.cmp(&rb.signal),
                    SortColumn::Field => ra.field.cmp(&rb.field),
                    SortColumn::Dbc1 => ra.dbc1.cmp(&rb.dbc1),
                    SortColumn::Dbc2 => ra.dbc2.cmp(&rb.dbc2),
                };
                if asc {
                    cmp
                } else {
                    cmp.reverse()
                }
            });
        }

        self.filtered_indices = indices;
    }

    pub fn reset_filters(&mut self) {
        self.search_query.clear();
        self.change_filter = ChangeKind::All;
        self.type_filter = TypeFilter::All;
        self.category_filter = "All Fields".to_string();
        self.type_dropdown_open = false;
        self.cat_dropdown_open = false;
        self.sort_column = None;
        self.sort_ascending = true;
        self.update_filter();
    }

    pub fn toggle_sort(&mut self, col: SortColumn) {
        if self.sort_column == Some(col) {
            if self.sort_ascending {
                self.sort_ascending = false;
            } else {
                self.sort_column = None;
                self.sort_ascending = true;
            }
        } else {
            self.sort_column = Some(col);
            self.sort_ascending = true;
        }
        self.update_filter();
    }

    pub fn open_message_inspector(&mut self, message: &str) {
        self.inspector_message = Some(message.to_string());
        self.inspector_signal = None;
    }

    pub fn open_signal_inspector(&mut self, signal: &str) {
        self.inspector_signal = Some(signal.to_string());
    }

    pub fn close_inspector(&mut self) {
        self.inspector_message = None;
        self.inspector_signal = None;
    }

    pub fn available_categories(&self) -> Vec<String> {
        let mut set = std::collections::BTreeSet::new();
        set.insert("All Fields".to_string());
        for res in &self.results {
            set.insert(res.field.clone());
        }
        set.into_iter().collect()
    }

    pub fn prompt_export_xlsx(&mut self) {
        if self.results.is_empty() {
            return;
        }
        let file = rfd::FileDialog::new()
            .set_title("Export Comparison to XLSX")
            .set_file_name("TwinCAN_Diff_Report.xlsx")
            .add_filter("Excel Workbook (*.xlsx)", &["xlsx"])
            .save_file();
        if let Some(path) = file {
            self.export_xlsx(&path);
        }
    }

    pub fn export_xlsx(&mut self, path: &Path) {
        if self.results.is_empty() {
            self.status_message = "No results to export.".to_string();
            self.status_is_error = true;
            return;
        }

        let path_str = path.to_string_lossy().to_string();
        match export_comparison_to_xlsx(&self.results, &path_str) {
            Ok(_) => {
                self.status_message = format!("✓ Report exported successfully to {}", path_str);
                self.status_is_error = false;
            }
            Err(e) => {
                self.status_message = format!("Export failed: {}", e);
                self.status_is_error = true;
            }
        }
    }
}
