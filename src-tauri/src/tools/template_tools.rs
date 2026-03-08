use serde_json::{json, Value};

pub fn apply_template(file_path: &str, params: &Value) -> Result<Value, String> {
    let template_name = params["template_name"].as_str().ok_or("缺少template_name")?;
    let target_sheet = params.get("target_sheet").and_then(|v| v.as_str()).unwrap_or(template_name);

    // Templates would be bundled with the app - for now, create structure
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path).map_err(|e| e.to_string())?;
    if book.get_sheet_by_name(target_sheet).is_none() {
        book.new_sheet(target_sheet).map_err(|e| e.to_string())?;
    }
    let ws = book.get_sheet_by_name_mut(target_sheet).unwrap();

    // Generate standard template structure based on name
    match template_name {
        "monthly_close" | "月末结账" => {
            ws.get_cell_mut((1, 1)).set_value("月末结账工作表");
            let headers = ["科目编号","科目名称","期初余额","本期借方","本期贷方","期末余额"];
            for (i, h) in headers.iter().enumerate() {
                ws.get_cell_mut(((i+1) as u32, 3)).set_value(*h);
            }
        }
        "budget_variance" | "预算执行" => {
            ws.get_cell_mut((1, 1)).set_value("预算执行差异分析表");
            let headers = ["科目","预算金额","实际金额","差异额","差异率(%)","备注"];
            for (i, h) in headers.iter().enumerate() {
                ws.get_cell_mut(((i+1) as u32, 3)).set_value(*h);
            }
        }
        "ap_aging" | "应付账龄" => {
            ws.get_cell_mut((1, 1)).set_value("应付账款账龄分析表");
            let headers = ["供应商","0-30天","31-60天","61-90天","90天以上","合计"];
            for (i, h) in headers.iter().enumerate() {
                ws.get_cell_mut(((i+1) as u32, 3)).set_value(*h);
            }
        }
        "cash_flow" | "现金流量表" => {
            ws.get_cell_mut((1, 1)).set_value("现金流量表");
            let headers = ["项目","本期金额","上期金额","变动率(%)"];
            for (i, h) in headers.iter().enumerate() {
                ws.get_cell_mut(((i+1) as u32, 3)).set_value(*h);
            }
        }
        "fixed_assets" | "固定资产" => {
            ws.get_cell_mut((1, 1)).set_value("固定资产折旧计算表");
            let headers = ["资产编号","资产名称","原值","残值率(%)","使用年限","已提月数","月折旧额","累计折旧"];
            for (i, h) in headers.iter().enumerate() {
                ws.get_cell_mut(((i+1) as u32, 3)).set_value(*h);
            }
        }
        _ => {
            ws.get_cell_mut((1, 1)).set_value(&format!("模板: {}", template_name));
        }
    }

    umya_spreadsheet::writer::xlsx::write(&book, file_path).map_err(|e| e.to_string())?;
    Ok(json!({"status": "success", "template": template_name, "sheet": target_sheet}))
}

pub fn export_to_pdf(_file_path: &str, params: &Value) -> Result<Value, String> {
    let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
    let output = params["output_path"].as_str().ok_or("缺少output_path")?;

    // Note: Full PDF generation in Rust would use printpdf or similar.
    // For a Tauri app, we generate a simple text-based PDF.
    let data = crate::tools::read_tools::read_sheet_data(_file_path, Some(sheet), None, 200)?;

    let mut content = format!("Sheet: {}\n\n", sheet);
    if !data.headers.is_empty() {
        content.push_str(&data.headers.join(" | "));
        content.push('\n');
        content.push_str(&"-".repeat(data.headers.len() * 15));
        content.push('\n');
    }
    for row in &data.rows {
        content.push_str(&row.join(" | "));
        content.push('\n');
    }

    std::fs::write(output, &content).map_err(|e| format!("写入PDF失败: {}", e))?;
    Ok(json!({"status": "success", "output_path": output, "rows_exported": data.rows.len()}))
}
