use serde::{Serialize, Deserialize};
use serde_json::{json, Value};
use umya_spreadsheet;

#[derive(Debug, Serialize, Deserialize)]
pub struct SheetData {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub row_count: usize,
    pub col_count: usize,
}

/// Parse "A1" -> (row, col) both 1-based
pub fn parse_cell_ref(cell: &str) -> (u32, u32) {
    let col_str: String = cell.chars().take_while(|c| c.is_alphabetic()).collect();
    let row_str: String = cell.chars().skip_while(|c| c.is_alphabetic()).collect();
    let row = row_str.parse::<u32>().unwrap_or(1);
    let col = col_letter_to_num(&col_str);
    (row, col)
}

pub fn col_letter_to_num(s: &str) -> u32 {
    let mut result = 0u32;
    for c in s.to_uppercase().chars() {
        if c.is_ascii_alphabetic() {
            result = result * 26 + (c as u32 - 'A' as u32 + 1);
        }
    }
    result.max(1)
}

pub fn col_num_to_letter(mut n: u32) -> String {
    let mut s = String::new();
    while n > 0 {
        n -= 1;
        s.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    if s.is_empty() { "A".to_string() } else { s }
}

/// Parse a range like "A1:D20" into ((r1,c1),(r2,c2))
fn parse_range(range: &str) -> Option<((u32, u32), (u32, u32))> {
    let parts: Vec<&str> = range.split(':').collect();
    if parts.len() != 2 { return None; }
    let start = parse_cell_ref(parts[0]);
    let end = parse_cell_ref(parts[1]);
    Some((start, end))
}

pub fn read_sheet_data(
    file_path: &str,
    sheet_name: Option<&str>,
    cell_range: Option<&str>,
    max_rows: usize,
) -> Result<SheetData, String> {
    let book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("无法读取文件: {}", e))?;

    let sname = sheet_name.unwrap_or_else(|| {
        book.get_sheet_collection().first()
            .map(|s| s.get_name())
            .unwrap_or("Sheet1")
    });

    let ws = book.get_sheet_by_name(sname)
        .ok_or_else(|| format!("工作表 '{}' 不存在", sname))?;

    let (max_r, max_c) = ws.get_highest_column_and_row();
    if max_r == 0 || max_c == 0 {
        return Ok(SheetData { headers: vec![], rows: vec![], row_count: 0, col_count: 0 });
    }

    // Determine actual range to read
    let (start_r, start_c, end_r, end_c) = if let Some(range_str) = cell_range {
        if let Some(((r1, c1), (r2, c2))) = parse_range(range_str) {
            (r1, c1, r2.min(max_r), c2.min(max_c))
        } else {
            (1, 1, max_r, max_c)
        }
    } else {
        (1, 1, max_r, max_c)
    };

    let limit_r = end_r.min(start_r + max_rows as u32);

    let mut all_rows: Vec<Vec<String>> = Vec::new();
    for r in start_r..=limit_r {
        let mut row = Vec::new();
        for c in start_c..=end_c {
            let val = ws.get_cell((c, r))
                .map(|cell| cell.get_value().to_string())
                .unwrap_or_default();
            let trimmed = val.trim();
            row.push(if trimmed.is_empty() { String::new() } else { val });
        }
        all_rows.push(row);
    }

    if all_rows.is_empty() {
        return Ok(SheetData { headers: vec![], rows: vec![], row_count: 0, col_count: 0 });
    }

    let headers = all_rows.remove(0);

    // Trim trailing empty columns
    let used_cols = (0..headers.len())
        .rev()
        .find(|&ci| {
            let h = headers.get(ci).map(|s| s.trim()).unwrap_or("");
            if !h.is_empty() { return true; }
            all_rows.iter().any(|row| {
                row.get(ci).map(|s| !s.trim().is_empty()).unwrap_or(false)
            })
        })
        .map(|i| i + 1)
        .unwrap_or(0);

    let headers: Vec<String> = headers.into_iter().take(used_cols).collect();
    let all_rows: Vec<Vec<String>> = all_rows
        .into_iter()
        .map(|row| row.into_iter().take(used_cols).collect())
        .collect();
    let col_count = headers.len();
    let row_count = all_rows.len();

    Ok(SheetData { headers, rows: all_rows, row_count, col_count })
}

#[derive(Debug, Serialize)]
pub struct SummaryData {
    pub sum: f64,
    pub average: f64,
    pub min: f64,
    pub max: f64,
    pub count: usize,
}

pub fn summarize_data(file_path: &str, sheet: &str, cell_range: &str) -> Result<SummaryData, String> {
    let book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("无法读取: {}", e))?;
    let ws = book.get_sheet_by_name(sheet)
        .ok_or_else(|| format!("工作表 '{}' 不存在", sheet))?;

    let parts: Vec<&str> = cell_range.split(':').collect();
    let (r1, c1) = parse_cell_ref(parts.first().unwrap_or(&"A1"));
    let (r2, c2) = if parts.len() > 1 { parse_cell_ref(parts[1]) } else { (r1, c1) };

    let mut values = Vec::new();
    for r in r1..=r2 {
        for c in c1..=c2 {
            if let Some(cell) = ws.get_cell((c, r)) {
                if let Ok(v) = cell.get_value().parse::<f64>() {
                    values.push(v);
                }
            }
        }
    }

    if values.is_empty() {
        return Ok(SummaryData { sum: 0.0, average: 0.0, min: 0.0, max: 0.0, count: 0 });
    }

    let sum: f64 = values.iter().sum();
    let count = values.len();
    let avg = sum / count as f64;
    let min = values.iter().cloned().fold(f64::MAX, f64::min);
    let max = values.iter().cloned().fold(f64::MIN, f64::max);

    Ok(SummaryData {
        sum: (sum * 100.0).round() / 100.0,
        average: (avg * 100.0).round() / 100.0,
        min: (min * 100.0).round() / 100.0,
        max: (max * 100.0).round() / 100.0,
        count,
    })
}

pub fn compare_sheets(file_path: &str, params: &Value) -> Result<Value, String> {
    let s1 = params["sheet1"].as_str().unwrap_or("Sheet1");
    let s2 = params["sheet2"].as_str().unwrap_or("Sheet2");
    let r1 = params.get("range1").and_then(|v| v.as_str());
    let r2 = params.get("range2").and_then(|v| v.as_str());

    let d1 = read_sheet_data(file_path, Some(s1), r1, 5000)?;
    let d2 = read_sheet_data(file_path, Some(s2), r2, 5000)?;

    let mut diffs = Vec::new();
    let max_len = d1.rows.len().max(d2.rows.len());
    for i in 0..max_len {
        let row1 = d1.rows.get(i);
        let row2 = d2.rows.get(i);
        if row1 != row2 {
            diffs.push(json!({
                "row_index": i + 2,
                "sheet1": row1,
                "sheet2": row2,
            }));
        }
    }
    if d1.headers != d2.headers {
        diffs.push(json!({"note": "表头不同", "sheet1_headers": d1.headers, "sheet2_headers": d2.headers}));
    }
    if d1.rows.len() != d2.rows.len() {
        diffs.push(json!({"note": format!("行数不同: {} vs {}", d1.rows.len(), d2.rows.len())}));
    }

    Ok(json!({"differences": diffs, "diff_count": diffs.len(), "status": if diffs.is_empty() { "一致" } else { "存在差异" }}))
}
