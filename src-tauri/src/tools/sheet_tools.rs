use serde_json::{json, Value};

pub fn create_sheet(file_path: &str, params: &Value) -> Result<Value, String> {
    let name = params["sheet_name"].as_str().ok_or("缺少sheet_name")?;
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    if book.get_sheet_by_name(name).is_some() {
        return Err(format!("工作表 '{}' 已存在", name));
    }
    book.new_sheet(name).map_err(|e| e.to_string())?;
    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "sheet_name": name}))
}

pub fn add_rows_columns(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let at_row = params.get("at_row").and_then(|v| v.as_u64()).map(|v| v as u32);
    let num_rows = params.get("num_rows").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let at_col = params.get("at_col").and_then(|v| v.as_u64()).map(|v| v as u32);
    let num_cols = params.get("num_cols").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name_mut(sheet).ok_or("工作表不存在")?;

    if let Some(row) = at_row {
        for _ in 0..num_rows {
            ws.insert_new_row(&row, &1);
        }
    }
    if let Some(col) = at_col {
        for _ in 0..num_cols {
            ws.insert_new_column_by_index(&col, &1);
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "rows_added": num_rows, "cols_added": num_cols}))
}

pub fn delete_rows_columns(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let delete_rows = params.get("delete_rows").and_then(|v| v.as_bool()).unwrap_or(false);
    let delete_cols = params.get("delete_cols").and_then(|v| v.as_bool()).unwrap_or(false);

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name_mut(sheet).ok_or("工作表不存在")?;

    if delete_rows {
        let sr = params["start_row"].as_u64().unwrap_or(1) as u32;
        let er = params["end_row"].as_u64().unwrap_or(sr as u64) as u32;
        let count = er - sr + 1;
        ws.remove_row(&sr, &count);
    }
    if delete_cols {
        let sc = params["start_col"].as_u64().unwrap_or(1) as u32;
        let ec = params["end_col"].as_u64().unwrap_or(sc as u64) as u32;
        let count = ec - sc + 1;
        ws.remove_column_by_index(&sc, &count);
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success"}))
}
