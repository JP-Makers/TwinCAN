pub mod compare;
pub mod dbc_loader;
pub mod xlsx_export;

pub use compare::{
    compare_dbc_files, compare_message_properties_for_results, compare_signal_properties_for_results,
    compare_signals_for_results, format_receivers, ComparisonResult,
};
pub use dbc_loader::load_dbc;
pub use xlsx_export::export_comparison_to_xlsx;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compare_sample_files() {
        let dbc1 = load_dbc("../../examples/1.dbc");
        let dbc2 = load_dbc("../../examples/2.dbc");

        assert!(dbc1.is_ok(), "Failed to load examples/1.dbc: {:?}", dbc1.err());
        assert!(dbc2.is_ok(), "Failed to load examples/2.dbc: {:?}", dbc2.err());

        let res = compare_dbc_files(&dbc1.unwrap(), &dbc2.unwrap());
        assert!(res.is_ok(), "Failed to compare DBC files: {:?}", res.err());

        let results = res.unwrap();
        assert!(!results.is_empty(), "Comparison results should not be empty");
    }
}
