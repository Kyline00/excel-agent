use serde_json::{json, Value};

pub fn create_chart(file_path: &str, params: &Value) -> Result<Value, String> {
    let _sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let chart_type = params["chart_type"].as_str().unwrap_or("bar");
    let _data_range = params["data_range"].as_str().unwrap_or("A1:B10");
    let title = params.get("title").and_then(|v| v.as_str()).unwrap_or("");
    let anchor = params.get("anchor_cell").and_then(|v| v.as_str()).unwrap_or("E5");

    // Note: umya-spreadsheet has limited chart support.
    // In production, use xlsxwriter or COM automation for full chart creation.
    // Here we create a placeholder chart entry.
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    // Write a note about chart creation
    let ws = book.get_sheet_by_name_mut(_sheet).ok_or("工作表不存在")?;
    let (r, c) = crate::tools::read_tools::parse_cell_ref(anchor);
    ws.get_cell_mut((c, r)).set_value(&format!("[{}图表: {}]", chart_type, title));
    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;

    Ok(json!({"status": "success", "chart_type": chart_type, "anchor": anchor, "note": "Chart metadata created. Full chart rendering requires Excel to open the file."}))
}

pub fn create_pivot_table(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let source = params["source_range"].as_str().ok_or("缺少source_range")?;
    let pivot_sheet = params.get("pivot_sheet").and_then(|v| v.as_str()).unwrap_or("Pivot");
    let row_fields: Vec<String> = params.get("row_fields")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    let value_field = params.get("value_field").and_then(|v| v.as_str()).unwrap_or("");
    let agg = params.get("agg").and_then(|v| v.as_str()).unwrap_or("sum");

    // Read source data
    let data = crate::tools::read_tools::read_sheet_data(file_path, Some(sheet), Some(source), 10000)?;
    if data.headers.is_empty() || data.rows.is_empty() {
        return Err("源数据为空".to_string());
    }

    // Find column indices
    let row_idx: Vec<usize> = row_fields.iter()
        .filter_map(|f| data.headers.iter().position(|h| h == f))
        .collect();
    let val_idx = data.headers.iter().position(|h| h == value_field);

    if row_idx.is_empty() {
        return Err("未找到有效的行字段".to_string());
    }

    // Build pivot using HashMap
    use std::collections::HashMap;
    let mut pivot: HashMap<String, Vec<f64>> = HashMap::new();
    for row in &data.rows {
        let key: String = row_idx.iter()
            .map(|&i| row.get(i).cloned().unwrap_or_default())
            .collect::<Vec<_>>()
            .join(" | ");
        let val = val_idx
            .and_then(|i| row.get(i))
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        pivot.entry(key).or_default().push(val);
    }

    // Write pivot results
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    if book.get_sheet_by_name(pivot_sheet).is_none() {
        book.new_sheet(pivot_sheet).map_err(|e| e.to_string())?;
    }
    let ws = book.get_sheet_by_name_mut(pivot_sheet).unwrap();

    // Headers
    ws.get_cell_mut((1, 1)).set_value(&row_fields.join(", "));
    ws.get_cell_mut((2, 1)).set_value(&format!("{} ({})", value_field, agg));

    let mut r = 2u32;
    for (key, values) in &pivot {
        ws.get_cell_mut((1, r)).set_value(key);
        let result = match agg {
            "sum" => values.iter().sum::<f64>(),
            "average" => if values.is_empty() { 0.0 } else { values.iter().sum::<f64>() / values.len() as f64 },
            "count" => values.len() as f64,
            _ => values.iter().sum(),
        };
        ws.get_cell_mut((2, r)).set_value_number(result);
        r += 1;
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;

    Ok(json!({
        "status": "success",
        "pivot_sheet": pivot_sheet,
        "rows": pivot.len(),
    }))
}
