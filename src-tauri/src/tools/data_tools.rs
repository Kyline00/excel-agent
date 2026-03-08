use serde_json::{json, Value};
use crate::tools::read_tools::{parse_cell_ref, col_num_to_letter, col_letter_to_num};

pub fn filter_data(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let range = params["cell_range"].as_str().ok_or("缺少cell_range")?;
    let column = params.get("column").and_then(|v| v.as_str());
    let operator = params.get("operator").and_then(|v| v.as_str());
    let value = params.get("value");

    let data = crate::tools::read_tools::read_sheet_data(file_path, Some(sheet), Some(range), 10000)?;
    let col_idx = column
        .and_then(|c| data.headers.iter().position(|h| h == c))
        .unwrap_or(0);

    let mut matched = Vec::new();
    let mut matched_data = Vec::new();
    for (i, row) in data.rows.iter().enumerate() {
        let cell_val = row.get(col_idx).cloned().unwrap_or_default();
        if matches_filter(&cell_val, operator, value) {
            matched.push(i + 2);
            matched_data.push(row.clone());
        }
    }

    Ok(json!({
        "matched_rows": matched,
        "count": matched.len(),
        "total_rows": data.rows.len(),
        "sample_data": matched_data.iter().take(10).collect::<Vec<_>>(),
        "status": "success",
    }))
}

fn matches_filter(cell_val: &str, operator: Option<&str>, value: Option<&Value>) -> bool {
    let op = match operator { Some(o) => o, None => return true };
    let val = match value { Some(v) => v, None => return true };

    match op {
        "eq" => {
            if let Some(s) = val.as_str() { cell_val == s }
            else if let Some(n) = val.as_f64() { cell_val.parse::<f64>().ok() == Some(n) }
            else { false }
        }
        "neq" => {
            if let Some(s) = val.as_str() { cell_val != s }
            else if let Some(n) = val.as_f64() { cell_val.parse::<f64>().ok() != Some(n) }
            else { false }
        }
        "gt" | "gte" | "lt" | "lte" => {
            let cv = cell_val.parse::<f64>().unwrap_or(f64::NAN);
            let vv = val.as_f64().unwrap_or(f64::NAN);
            match op {
                "gt" => cv > vv, "gte" => cv >= vv,
                "lt" => cv < vv, "lte" => cv <= vv,
                _ => false,
            }
        }
        "contains" => {
            let s = val.as_str().unwrap_or("");
            cell_val.contains(s)
        }
        "empty" => cell_val.trim().is_empty(),
        "not_empty" => !cell_val.trim().is_empty(),
        _ => false,
    }
}

pub fn sort_data(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let range = params["cell_range"].as_str().ok_or("缺少cell_range")?;
    let ascending = params.get("ascending").and_then(|v| v.as_bool()).unwrap_or(true);
    let sort_columns: Vec<String> = params.get("sort_columns")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();

    let parts: Vec<&str> = range.split(':').collect();
    if parts.len() < 2 { return Err("需要范围格式 A1:D20".to_string()); }
    let (r1, c1) = parse_cell_ref(parts[0]);
    let (r2, c2) = parse_cell_ref(parts[1]);

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;

    // Read header row to find sort column index
    let ws = book.get_sheet_by_name(sheet).ok_or("工作表不存在")?;
    let mut headers = Vec::new();
    for c in c1..=c2 {
        let val = ws.get_cell((c, r1)).map(|cell| cell.get_value().to_string()).unwrap_or_default();
        headers.push(val);
    }

    // Determine sort column index (0-based relative to range)
    let sort_col_idx = if !sort_columns.is_empty() {
        let col_name = &sort_columns[0];
        headers.iter().position(|h| h == col_name).unwrap_or(0)
    } else {
        0
    };

    let ws = book.get_sheet_by_name_mut(sheet).ok_or("工作表不存在")?;

    // Read data rows (skip header)
    let data_start = r1 + 1;
    let mut rows_data: Vec<Vec<String>> = Vec::new();
    for r in data_start..=r2 {
        let mut row = Vec::new();
        for c in c1..=c2 {
            let v = ws.get_cell((c, r)).map(|c| c.get_value().to_string()).unwrap_or_default();
            row.push(v);
        }
        rows_data.push(row);
    }

    // Sort by the specified column
    rows_data.sort_by(|a, b| {
        let va_str = a.get(sort_col_idx).unwrap_or(&String::new()).clone();
        let vb_str = b.get(sort_col_idx).unwrap_or(&String::new()).clone();
        let va = va_str.parse::<f64>();
        let vb = vb_str.parse::<f64>();
        let ord = match (va, vb) {
            (Ok(fa), Ok(fb)) => fa.partial_cmp(&fb).unwrap_or(std::cmp::Ordering::Equal),
            _ => va_str.cmp(&vb_str),
        };
        if ascending { ord } else { ord.reverse() }
    });

    // Write back sorted data (preserving header)
    for (ri, row) in rows_data.iter().enumerate() {
        for (ci, val) in row.iter().enumerate() {
            let r = data_start + ri as u32;
            let c = c1 + ci as u32;
            let cell = ws.get_cell_mut((c, r));
            if let Ok(f) = val.parse::<f64>() { cell.set_value_number(f); }
            else { cell.set_value(val); }
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "rows_sorted": rows_data.len(), "sort_column": sort_columns.first().unwrap_or(&"第一列".to_string())}))
}

pub fn find_replace(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let find = params["find_text"].as_str().ok_or("缺少find_text")?;
    let replace = params["replace_text"].as_str().ok_or("缺少replace_text")?;

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name_mut(sheet).ok_or("工作表不存在")?;

    let (max_c, max_r) = ws.get_highest_column_and_row();
    let mut count = 0u32;
    let mut affected_cells = Vec::new();
    for r in 1..=max_r {
        for c in 1..=max_c {
            if let Some(cell) = ws.get_cell((c, r)) {
                let val = cell.get_value().to_string();
                if val.contains(find) {
                    let new_val = val.replace(find, replace);
                    ws.get_cell_mut((c, r)).set_value(&new_val);
                    affected_cells.push(format!("{}{}", col_num_to_letter(c), r));
                    count += 1;
                }
            }
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "replacements": count, "affected_cells": affected_cells.iter().take(20).collect::<Vec<_>>()}))
}

pub fn validate_data(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let range = params["cell_range"].as_str().ok_or("缺少cell_range")?;
    let check_outliers = params.get("check_outliers").and_then(|v| v.as_bool()).unwrap_or(true);
    let threshold = params.get("outlier_zscore_threshold").and_then(|v| v.as_f64()).unwrap_or(3.0);

    let book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name(sheet).ok_or("工作表不存在")?;

    let parts: Vec<&str> = range.split(':').collect();
    let (r1, c1) = parse_cell_ref(parts[0]);
    let (r2, c2) = if parts.len() > 1 { parse_cell_ref(parts[1]) } else { (r1, c1) };

    let mut issues: Vec<Value> = Vec::new();
    let mut numerics: Vec<(String, f64)> = Vec::new();
    let mut empty_count = 0u32;

    for r in r1..=r2 {
        for c in c1..=c2 {
            let addr = format!("{}{}", col_num_to_letter(c), r);
            match ws.get_cell((c, r)) {
                None => { issues.push(json!({"cell": addr, "type": "empty", "detail": "空单元格"})); empty_count += 1; }
                Some(cell) => {
                    let val = cell.get_value().to_string();
                    if val.is_empty() {
                        issues.push(json!({"cell": addr, "type": "empty", "detail": "空单元格"}));
                        empty_count += 1;
                    } else if let Ok(f) = val.parse::<f64>() {
                        numerics.push((addr, f));
                        if f < 0.0 {
                            issues.push(json!({"cell": &numerics.last().unwrap().0, "type": "negative", "detail": format!("负数: {}", f)}));
                        }
                    }
                }
            }
        }
    }

    // Outlier detection
    if check_outliers && numerics.len() >= 4 {
        let values: Vec<f64> = numerics.iter().map(|(_, v)| *v).collect();
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64;
        let stdev = variance.sqrt();
        if stdev > 0.0 {
            for (addr, v) in &numerics {
                let z = ((v - mean) / stdev).abs();
                if z > threshold {
                    issues.push(json!({"cell": addr, "type": "outlier", "detail": format!("异常值 Z={:.2} > {}", z, threshold), "value": v}));
                }
            }
        }
    }

    let total_cells = ((r2 - r1 + 1) * (c2 - c1 + 1)) as usize;
    Ok(json!({
        "status": if issues.is_empty() { "数据质量良好" } else { "存在数据问题" },
        "total_cells": total_cells,
        "empty_cells": empty_count,
        "numeric_cells": numerics.len(),
        "total_issues": issues.len(),
        "issues": issues.iter().take(50).collect::<Vec<_>>(),
    }))
}

/// ─── NEW: 列运算工具 ────────────────────────────────────────
/// 对整列数据进行数学运算（加减乘除），结果写入目标列
pub fn column_compute(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let source_col = params["source_column"].as_str().ok_or("缺少source_column")?;
    let target_col = params["target_column"].as_str().ok_or("缺少target_column")?;
    let operation = params["operation"].as_str().ok_or("缺少operation")?;
    let operand = params.get("operand").and_then(|v| v.as_f64()).unwrap_or(1.0);
    let start_row = params.get("start_row").and_then(|v| v.as_u64()).unwrap_or(2) as u32;

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name_mut(sheet).ok_or("工作表不存在")?;

    let src_col = col_letter_to_num(source_col);
    let tgt_col = col_letter_to_num(target_col);
    let (_, max_r) = ws.get_highest_column_and_row();

    let mut count = 0u32;
    for r in start_row..=max_r {
        let val_str = ws.get_cell((src_col, r))
            .map(|c| c.get_value().to_string())
            .unwrap_or_default();
        if let Ok(val) = val_str.parse::<f64>() {
            let result = match operation {
                "add" | "plus" => val + operand,
                "subtract" | "minus" => val - operand,
                "multiply" | "times" => val * operand,
                "divide" => if operand != 0.0 { val / operand } else { continue },
                "percentage" => val * operand / 100.0,
                "round" => (val * 100.0).round() / 100.0,
                _ => continue,
            };
            let rounded = (result * 100.0).round() / 100.0;
            ws.get_cell_mut((tgt_col, r)).set_value_number(rounded);
            count += 1;
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "cells_computed": count, "operation": operation, "source": source_col, "target": target_col}))
}

/// ─── NEW: 去重工具 ────────────────────────────────────────
pub fn remove_duplicates(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let range = params["cell_range"].as_str().ok_or("缺少cell_range")?;
    let key_column = params.get("key_column").and_then(|v| v.as_str());
    let remove_empty = params.get("remove_empty_rows").and_then(|v| v.as_bool()).unwrap_or(false);

    let parts: Vec<&str> = range.split(':').collect();
    if parts.len() < 2 { return Err("需要范围".to_string()); }
    let (r1, c1) = parse_cell_ref(parts[0]);
    let (r2, c2) = parse_cell_ref(parts[1]);

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;

    // Read header to find key column
    let ws = book.get_sheet_by_name(sheet).ok_or("工作表不存在")?;
    let mut headers = Vec::new();
    for c in c1..=c2 {
        headers.push(ws.get_cell((c, r1)).map(|cell| cell.get_value().to_string()).unwrap_or_default());
    }

    let key_idx = key_column
        .and_then(|k| headers.iter().position(|h| h == k))
        .unwrap_or(0);

    // Read all data rows
    let mut rows: Vec<(u32, Vec<String>)> = Vec::new();
    for r in (r1 + 1)..=r2 {
        let mut row = Vec::new();
        for c in c1..=c2 {
            row.push(ws.get_cell((c, r)).map(|cell| cell.get_value().to_string()).unwrap_or_default());
        }
        rows.push((r, row));
    }

    // Identify rows to keep
    let mut seen = std::collections::HashSet::new();
    let mut keep_rows: Vec<Vec<String>> = Vec::new();
    let mut removed = 0u32;

    for (_r, row) in &rows {
        // Remove empty rows
        if remove_empty && row.iter().all(|v| v.trim().is_empty()) {
            removed += 1;
            continue;
        }
        let key = row.get(key_idx).cloned().unwrap_or_default();
        if key.trim().is_empty() && !remove_empty {
            keep_rows.push(row.clone());
            continue;
        }
        if seen.insert(key) {
            keep_rows.push(row.clone());
        } else {
            removed += 1;
        }
    }

    // Write back
    let ws = book.get_sheet_by_name_mut(sheet).ok_or("工作表不存在")?;
    let data_start = r1 + 1;
    for (ri, row) in keep_rows.iter().enumerate() {
        let r = data_start + ri as u32;
        for (ci, val) in row.iter().enumerate() {
            let c = c1 + ci as u32;
            let cell = ws.get_cell_mut((c, r));
            if let Ok(f) = val.parse::<f64>() { cell.set_value_number(f); }
            else { cell.set_value(val); }
        }
    }
    // Clear remaining rows
    for r in (data_start + keep_rows.len() as u32)..=r2 {
        for c in c1..=c2 {
            ws.get_cell_mut((c, r)).set_value("");
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "rows_removed": removed, "rows_remaining": keep_rows.len()}))
}

/// ─── NEW: 对账核对工具 ────────────────────────────────────────
pub fn reconcile_data(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let col_a = params["column_a"].as_str().ok_or("缺少column_a")?;
    let col_b = params["column_b"].as_str().ok_or("缺少column_b")?;
    let result_col = params.get("result_column").and_then(|v| v.as_str());
    let tolerance = params.get("tolerance").and_then(|v| v.as_f64()).unwrap_or(0.01);

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name_mut(sheet).ok_or("工作表不存在")?;

    let ca = col_letter_to_num(col_a);
    let cb = col_letter_to_num(col_b);
    let (_, max_r) = ws.get_highest_column_and_row();

    let mut matched = 0u32;
    let mut mismatched = 0u32;
    let mut diffs: Vec<Value> = Vec::new();

    // If result_column specified, write reconciliation results there
    let rc = result_col.map(|r| col_letter_to_num(r));

    for r in 2..=max_r {
        let va = ws.get_cell((ca, r)).map(|c| c.get_value().to_string()).unwrap_or_default();
        let vb = ws.get_cell((cb, r)).map(|c| c.get_value().to_string()).unwrap_or_default();

        let na = va.parse::<f64>();
        let nb = vb.parse::<f64>();

        let is_match = match (&na, &nb) {
            (Ok(a), Ok(b)) => (a - b).abs() <= tolerance,
            _ => va == vb,
        };

        if is_match {
            matched += 1;
            if let Some(rc_col) = rc {
                ws.get_cell_mut((rc_col, r)).set_value("✓ 一致");
            }
        } else {
            mismatched += 1;
            let diff = match (&na, &nb) {
                (Ok(a), Ok(b)) => format!("差异: {:.2}", a - b),
                _ => format!("不一致: '{}' vs '{}'", va, vb),
            };
            diffs.push(json!({"row": r, "col_a": va, "col_b": vb, "diff": &diff}));
            if let Some(rc_col) = rc {
                ws.get_cell_mut((rc_col, r)).set_value(&format!("✗ {}", diff));
            }
        }
    }

    if rc.is_some() {
        umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    }

    Ok(json!({
        "status": "success",
        "matched": matched,
        "mismatched": mismatched,
        "total_rows": matched + mismatched,
        "differences": diffs.iter().take(50).collect::<Vec<_>>(),
    }))
}

/// ─── NEW: 跨表/跨范围复制 ────────────────────────────────────────
pub fn copy_range(file_path: &str, params: &Value) -> Result<Value, String> {
    let src_sheet = params["source_sheet"].as_str().ok_or("缺少source_sheet")?;
    let src_range = params["source_range"].as_str().ok_or("缺少source_range")?;
    let tgt_sheet = params["target_sheet"].as_str().ok_or("缺少target_sheet")?;
    let tgt_start = params["target_start"].as_str().ok_or("缺少target_start")?;

    // Read source data
    let data = crate::tools::read_tools::read_sheet_data(file_path, Some(src_sheet), Some(src_range), 10000)?;

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    if book.get_sheet_by_name(tgt_sheet).is_none() {
        book.new_sheet(tgt_sheet).map_err(|e| e.to_string())?;
    }
    let ws = book.get_sheet_by_name_mut(tgt_sheet).unwrap();

    let (start_r, start_c) = parse_cell_ref(tgt_start);
    let mut cells = 0u32;

    // Write headers
    for (ci, h) in data.headers.iter().enumerate() {
        ws.get_cell_mut((start_c + ci as u32, start_r)).set_value(h);
        cells += 1;
    }
    // Write data rows
    for (ri, row) in data.rows.iter().enumerate() {
        for (ci, val) in row.iter().enumerate() {
            let r = start_r + 1 + ri as u32;
            let c = start_c + ci as u32;
            let cell = ws.get_cell_mut((c, r));
            if let Ok(f) = val.parse::<f64>() { cell.set_value_number(f); }
            else { cell.set_value(val); }
            cells += 1;
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({
        "status": "success",
        "cells_copied": cells,
        "rows": data.rows.len() + 1,
        "source": format!("{}!{}", src_sheet, src_range),
        "target": format!("{}!{}", tgt_sheet, tgt_start),
    }))
}
