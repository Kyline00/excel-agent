use serde_json::{json, Value};
use umya_spreadsheet;
use crate::tools::read_tools::{parse_cell_ref, col_num_to_letter};

pub fn write_cell_value(file_path: &str, sheet: &str, cell: &str, value: &Value) -> Result<Value, String> {
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("无法读取: {}", e))?;

    if book.get_sheet_by_name(sheet).is_none() {
        book.new_sheet(sheet).map_err(|e| format!("无法创建工作表 '{}': {}", sheet, e))?;
    }
    let ws = book.get_sheet_by_name_mut(sheet)
        .ok_or_else(|| format!("无法获取工作表 '{}'", sheet))?;

    let (row, col) = parse_cell_ref(cell);
    let cell_obj = ws.get_cell_mut((col, row));

    match value {
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                cell_obj.set_value_number(f);
            }
        }
        Value::String(s) => {
            let s_trimmed = s.trim();
            // If the string looks like a number, write as number
            if let Ok(f) = s_trimmed.parse::<f64>() {
                cell_obj.set_value_number(f);
            } else {
                cell_obj.set_value(s);
            }
        }
        Value::Bool(b) => { cell_obj.set_value(if *b { "TRUE" } else { "FALSE" }); }
        _ => { cell_obj.set_value(&value.to_string()); }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path)
        .map_err(|e| format!("保存失败: {}", e))?;

    Ok(json!({"status": "success", "cell": cell, "value": value}))
}

pub fn write_range_data(file_path: &str, sheet: &str, start_cell: &str, data: &[Value]) -> Result<Value, String> {
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("无法读取: {}", e))?;

    if book.get_sheet_by_name(sheet).is_none() {
        book.new_sheet(sheet).map_err(|e| format!("创建工作表失败: {}", e))?;
    }
    let ws = book.get_sheet_by_name_mut(sheet).unwrap();

    let (start_row, start_col) = parse_cell_ref(start_cell);
    let mut cells_written = 0u32;

    for (ri, row_val) in data.iter().enumerate() {
        if let Some(row_arr) = row_val.as_array() {
            for (ci, val) in row_arr.iter().enumerate() {
                let r = start_row + ri as u32;
                let c = start_col + ci as u32;
                let cell = ws.get_cell_mut((c, r));
                match val {
                    Value::Number(n) => {
                        if let Some(f) = n.as_f64() { cell.set_value_number(f); }
                    }
                    Value::String(s) => {
                        if let Ok(f) = s.trim().parse::<f64>() {
                            cell.set_value_number(f);
                        } else {
                            cell.set_value(s);
                        }
                    }
                    _ => { cell.set_value(&val.to_string()); }
                }
                cells_written += 1;
            }
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path)
        .map_err(|e| format!("保存失败: {}", e))?;

    let end_row = start_row + data.len().saturating_sub(1) as u32;
    let end_col = start_col + data.first()
        .and_then(|r| r.as_array())
        .map(|a| a.len().saturating_sub(1) as u32)
        .unwrap_or(0);

    Ok(json!({
        "status": "success",
        "cells_written": cells_written,
        "range": format!("{}:{}{}", start_cell, col_num_to_letter(end_col + 1), end_row)
    }))
}

pub fn insert_formula(
    file_path: &str, sheet: &str,
    cell: Option<&str>, start_cell: Option<&str>, end_cell: Option<&str>,
    formula: &str,
) -> Result<Value, String> {
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("无法读取: {}", e))?;
    let ws = book.get_sheet_by_name_mut(sheet)
        .ok_or_else(|| format!("工作表 '{}' 不存在", sheet))?;

    let mut count = 0u32;
    let clean_formula = formula.trim();

    // Single cell formula
    if let Some(c) = cell {
        let (r, col) = parse_cell_ref(c);
        // If formula starts with =, set as formula; otherwise set as value
        if clean_formula.starts_with('=') {
            ws.get_cell_mut((col, r)).set_formula(clean_formula);
        } else {
            ws.get_cell_mut((col, r)).set_value(clean_formula);
        }
        count = 1;
    }
    // Range of formulas with {row}/{col} placeholders
    else if let (Some(sc), Some(ec)) = (start_cell, end_cell) {
        let (sr, scol) = parse_cell_ref(sc);
        let (er, ecol) = parse_cell_ref(ec);
        for r in sr..=er {
            for c in scol..=ecol {
                let resolved = clean_formula
                    .replace("{row}", &r.to_string())
                    .replace("{col}", &col_num_to_letter(c));
                if resolved.starts_with('=') {
                    ws.get_cell_mut((c, r)).set_formula(&resolved);
                } else {
                    ws.get_cell_mut((c, r)).set_value(&resolved);
                }
                count += 1;
            }
        }
    } else {
        return Err("需要指定 cell 或 start_cell+end_cell".to_string());
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path)
        .map_err(|e| format!("保存失败: {}", e))?;

    Ok(json!({"status": "success", "formulas_inserted": count}))
}
