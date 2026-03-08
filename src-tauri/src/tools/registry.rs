use crate::tools::{read_tools, write_tools, format_tools, chart_tools, data_tools, sheet_tools, template_tools, schemas};
use serde_json::Value;

pub struct ToolRegistry;

impl ToolRegistry {
    pub fn new() -> Self { Self }

    pub fn get_all_schemas(&self) -> Vec<Value> {
        schemas::get_all_schemas()
    }

    pub fn invoke(&self, name: &str, params: &Value) -> Result<Value, String> {
        let fp = params["file_path"].as_str().unwrap_or("").to_string();
        match name {
            "explain_understanding" => {
                let interpretation = params["interpretation"]
                    .as_str()
                    .unwrap_or("无法解析理解内容")
                    .to_string();
                Ok(serde_json::Value::String(interpretation))
            }
            "read_sheet_data" => {
                let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
                let range = params.get("cell_range").and_then(|v| v.as_str());
                let mr = params["max_rows"].as_u64().unwrap_or(1000) as usize;
                let r = read_tools::read_sheet_data(&fp, Some(sheet), range, mr)?;
                Ok(serde_json::to_value(r).unwrap())
            }
            "write_cell_value" => {
                let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
                let cell = params["cell"].as_str().ok_or("缺少cell参数")?;
                let value = &params["value"];
                write_tools::write_cell_value(&fp, sheet, cell, value)
            }
            "write_range_data" => {
                let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
                let start = params["start_cell"].as_str().ok_or("缺少start_cell")?;
                let data = params["data"].as_array().ok_or("缺少data数组")?;
                write_tools::write_range_data(&fp, sheet, start, data)
            }
            "insert_formula" => {
                let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
                let cell = params.get("cell").and_then(|v| v.as_str());
                let start = params.get("start_cell").and_then(|v| v.as_str());
                let end = params.get("end_cell").and_then(|v| v.as_str());
                let formula = params["formula"].as_str().unwrap_or("");
                write_tools::insert_formula(&fp, sheet, cell, start, end, formula)
            }
            "apply_cell_format" => {
                format_tools::apply_cell_format(&fp, params)
            }
            "apply_number_format" => {
                format_tools::apply_number_format(&fp, params)
            }
            "create_chart" => {
                chart_tools::create_chart(&fp, params)
            }
            "create_pivot_table" => {
                chart_tools::create_pivot_table(&fp, params)
            }
            "filter_data" => {
                data_tools::filter_data(&fp, params)
            }
            "sort_data" => {
                data_tools::sort_data(&fp, params)
            }
            "find_replace" => {
                data_tools::find_replace(&fp, params)
            }
            "validate_data" => {
                data_tools::validate_data(&fp, params)
            }
            "summarize_data" => {
                let sheet = params["sheet"].as_str().unwrap_or("Sheet1");
                let range = params["cell_range"].as_str().ok_or("缺少cell_range")?;
                let r = read_tools::summarize_data(&fp, sheet, range)?;
                Ok(serde_json::to_value(r).unwrap())
            }
            "compare_sheets" => {
                read_tools::compare_sheets(&fp, params)
            }
            // ─── New tools ────────────────────────────────────
            "column_compute" => {
                data_tools::column_compute(&fp, params)
            }
            "remove_duplicates" => {
                data_tools::remove_duplicates(&fp, params)
            }
            "reconcile_data" => {
                data_tools::reconcile_data(&fp, params)
            }
            "copy_range" => {
                data_tools::copy_range(&fp, params)
            }
            // ─── Sheet / template / format tools ──────────────
            "create_sheet" => {
                sheet_tools::create_sheet(&fp, params)
            }
            "add_rows_columns" => {
                sheet_tools::add_rows_columns(&fp, params)
            }
            "delete_rows_columns" => {
                sheet_tools::delete_rows_columns(&fp, params)
            }
            "merge_unmerge_cells" => {
                format_tools::merge_unmerge_cells(&fp, params)
            }
            "apply_template" => {
                template_tools::apply_template(&fp, params)
            }
            "export_to_pdf" => {
                template_tools::export_to_pdf(&fp, params)
            }
            _ => Err(format!("未知工具: {}", name)),
        }
    }
}
