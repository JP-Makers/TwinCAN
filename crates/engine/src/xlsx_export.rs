use crate::compare::ComparisonResult;
use rust_xlsxwriter::{Color, Format, FormatBorder, Workbook};
use std::collections::HashMap;
use std::error::Error;

pub fn export_comparison_to_xlsx(
    results: &[ComparisonResult],
    path: &str,
) -> Result<(), Box<dyn Error>> {
    let mut workbook = Workbook::new();

    // Group results by logical category based on result_type and field
    let mut categorized_results: HashMap<String, Vec<&ComparisonResult>> = HashMap::new();

    for res in results {
        let category = match res.result_type.as_str() {
            "Message" => match res.field.as_str() {
                "Exists" => "Message Exists".to_string(),
                "DLC" => "Message DLC".to_string(),
                "Cycle Time" => "Message Cycle Time".to_string(),
                "Transmitter" => "Message Transmitter".to_string(),
                "Tx Method" => "Message Tx Method".to_string(),
                "Message ID" => "Message ID".to_string(),
                "ID Format" => "Message ID Format".to_string(),
                _ => "Other Messages".to_string(),
            },
            "Signal" => match res.field.as_str() {
                "Exists" => "Signal Exists".to_string(),
                "Start Bit (Vector)" | "Start Bit (Raw)" => "Start Bit".to_string(),
                "Length" => "Length".to_string(),
                "Factor" | "Offset" => "Factor & Offset".to_string(),
                "Min Value" | "Max Value" => "Min & Max".to_string(),
                "Initial Value (Vector)" | "Initial Value (Raw)" => "Initial Value".to_string(),
                "Byte Order" => "Byte Order".to_string(),
                "Unit" => "Unit".to_string(),
                "Receivers" => "Receivers".to_string(),
                "Value Type" | "Multiplexer Type" => "Type & Multiplexer".to_string(),
                f if f.starts_with("Value") && f.ends_with("Description") => {
                    "Value Descriptions".to_string()
                }
                _ => "Other".to_string(),
            },
            _ => "Unknown".to_string(),
        };

        categorized_results
            .entry(category)
            .or_default()
            .push(res);
    }

    // Formats
    let header_format = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x4F81BD))
        .set_border(FormatBorder::Thin)
        .set_border_color(Color::RGB(0x8EA9DB));

    let cell_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_border_color(Color::RGB(0x8EA9DB));

    let link_format = Format::new()
        .set_font_color(Color::Blue)
        .set_underline(rust_xlsxwriter::FormatUnderline::Single)
        .set_border(FormatBorder::Thin)
        .set_border_color(Color::RGB(0x8EA9DB));

    // Create worksheets for each category
    let mut categories: Vec<String> = categorized_results.keys().cloned().collect();
    categories.sort();

    // --- Main Index Sheet ---
    {
        let main_sheet = workbook.add_worksheet();
        main_sheet.set_name("Main")?;

        // Write headers
        main_sheet.write_string_with_format(0, 0, "Category", &header_format)?;
        main_sheet.write_string_with_format(0, 1, "Link", &header_format)?;
        main_sheet.write_string_with_format(0, 2, "Differences", &header_format)?;

        for (i, category) in categories.iter().enumerate() {
            let row = (i + 1) as u32;
            let safe_name: String = category.chars().take(31).collect();
            let count = categorized_results.get(category).unwrap().len();

            main_sheet.write_string_with_format(row, 0, category, &cell_format)?;

            let formula = format!(
                "=HYPERLINK(\"#'{}'!A1\", \"Go to '{}'\")",
                safe_name.replace("'", "''"),
                safe_name.replace("\"", "\"\"")
            );
            main_sheet.write_formula_with_format(row, 1, formula.as_str(), &link_format)?;

            main_sheet.write_number_with_format(row, 2, count as f64, &cell_format)?;
        }

        main_sheet.autofilter(0, 0, categories.len() as u32, 2)?;
        main_sheet.set_column_width(0, 30)?;
        main_sheet.set_column_width(1, 35)?;
        main_sheet.set_column_width(2, 15)?;
    }

    // --- Individual Category Sheets ---
    for category in categories {
        let sheet = workbook.add_worksheet();
        // Sheet names have a max length of 31 chars in Excel
        let safe_name: String = category.chars().take(31).collect();
        sheet.set_name(&safe_name)?;

        // Write headers
        sheet.write_string_with_format(0, 0, "Type", &header_format)?;
        sheet.write_string_with_format(0, 1, "Message", &header_format)?;
        sheet.write_string_with_format(0, 2, "Signal", &header_format)?;
        sheet.write_string_with_format(0, 3, "Field", &header_format)?;
        sheet.write_string_with_format(0, 4, "DBC1", &header_format)?;
        sheet.write_string_with_format(0, 5, "DBC2", &header_format)?;

        // Write rows
        let rows = categorized_results.get(&category).unwrap();
        for (row_idx, row_data) in rows.iter().enumerate() {
            let row = (row_idx + 1) as u32;
            sheet.write_string_with_format(row, 0, &row_data.result_type, &cell_format)?;
            sheet.write_string_with_format(row, 1, &row_data.message, &cell_format)?;
            sheet.write_string_with_format(row, 2, &row_data.signal, &cell_format)?;
            sheet.write_string_with_format(row, 3, &row_data.field, &cell_format)?;
            sheet.write_string_with_format(row, 4, &row_data.dbc1, &cell_format)?;
            sheet.write_string_with_format(row, 5, &row_data.dbc2, &cell_format)?;
        }

        // Apply autofilter to the table range
        sheet.autofilter(0, 0, rows.len() as u32, 5)?;

        // Autofit columns (approximate by setting max width)
        sheet.set_column_width(0, 10)?;
        sheet.set_column_width(1, 20)?;
        sheet.set_column_width(2, 20)?;
        sheet.set_column_width(3, 25)?;
        sheet.set_column_width(4, 20)?;
        sheet.set_column_width(5, 20)?;
    }

    workbook.save(path)?;
    Ok(())
}
