use serde_json::{json, Value};
use umya_spreadsheet;
use crate::tools::read_tools::parse_cell_ref;

pub fn apply_cell_format(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let range = params["cell_range"].as_str().ok_or("缺少cell_range")?;

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name_mut(sheet).ok_or(format!("工作表 '{}' 不存在", sheet))?;

    let parts: Vec<&str> = range.split(':').collect();
    let (r1, c1) = parse_cell_ref(parts[0]);
    let (r2, c2) = if parts.len() > 1 { parse_cell_ref(parts[1]) } else { (r1, c1) };

    let mut count = 0u32;
    for r in r1..=r2 {
        for c in c1..=c2 {
            let cell = ws.get_cell_mut((c, r));
            let style = cell.get_style_mut();
            if let Some(bold) = params.get("bold").and_then(|v| v.as_bool()) {
                style.get_font_mut().set_bold(bold);
            }
            if let Some(size) = params.get("font_size").and_then(|v| v.as_f64()) {
                style.get_font_mut().set_size(size);
            }
            if let Some(color) = params.get("font_color").and_then(|v| v.as_str()) {
                style.get_font_mut().get_color_mut().set_argb(color);
            }
            if let Some(fill) = params.get("fill_color").and_then(|v| v.as_str()) {
                style.set_background_color(fill);
            }
            if let Some(h) = params.get("horizontal").and_then(|v| v.as_str()) {
                let align = match h {
                    "center" => umya_spreadsheet::structs::HorizontalAlignmentValues::Center,
                    "right" => umya_spreadsheet::structs::HorizontalAlignmentValues::Right,
                    _ => umya_spreadsheet::structs::HorizontalAlignmentValues::Left,
                };
                style.get_alignment_mut().set_horizontal(align);
            }
            count += 1;
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "cells_modified": count}))
}

pub fn apply_number_format(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let range = params["cell_range"].as_str().ok_or("缺少cell_range")?;
    let fmt = params["number_format"].as_str().ok_or("缺少number_format")?;

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name_mut(sheet).ok_or(format!("工作表不存在"))?;

    let parts: Vec<&str> = range.split(':').collect();
    let (r1, c1) = parse_cell_ref(parts[0]);
    let (r2, c2) = if parts.len() > 1 { parse_cell_ref(parts[1]) } else { (r1, c1) };
    let mut count = 0u32;
    for r in r1..=r2 {
        for c in c1..=c2 {
            ws.get_cell_mut((c, r)).get_style_mut()
                .get_number_format_mut().set_format_code(fmt);
            count += 1;
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "cells_modified": count}))
}

pub fn merge_unmerge_cells(file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let range = params["cell_range"].as_str().ok_or("缺少cell_range")?;
    let merge = params["merge"].as_bool().unwrap_or(true);

    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    let ws = book.get_sheet_by_name_mut(sheet).ok_or(format!("工作表不存在"))?;

    if merge {
        ws.add_merge_cells(range);
    } else {
        // umya-spreadsheet does not provide remove_merge_cells; unmerge not supported
        return Err("取消合并单元格当前不受支持，请手动在 Excel 中操作".to_string());
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    let action = if merge { "merged" } else { "unmerged" };
    Ok(json!({"status": "success", "action": action, "range": range}))
}
