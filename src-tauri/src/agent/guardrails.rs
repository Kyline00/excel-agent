use std::collections::HashSet;
use std::path::Path;

pub const CONFIRMATION_OPS: &[&str] = &["delete_rows_columns", "find_replace", "export_to_pdf"];

pub struct Guardrails {
    forbidden_ops: HashSet<String>,
}

impl Guardrails {
    pub fn new() -> Self {
        Self { forbidden_ops: HashSet::new() }
    }

    pub fn with_forbidden(forbidden: Vec<String>) -> Self {
        Self { forbidden_ops: forbidden.into_iter().collect() }
    }

    pub fn is_allowed(&self, tool_name: &str, params: &serde_json::Value) -> (bool, String) {
        if self.forbidden_ops.contains(tool_name) {
            return (false, format!("工具 '{}' 在禁止列表中", tool_name));
        }

        // Path safety check
        if let Some(fp) = params.get("file_path").and_then(|v| v.as_str()) {
            let resolved = Path::new(fp);
            let blocked = ["/etc", "/usr", "/bin", "/sbin", "/System"];
            for prefix in blocked {
                if resolved.starts_with(prefix) {
                    return (false, format!("不允许操作系统目录: {}", fp));
                }
            }
        }

        (true, String::new())
    }

    pub fn requires_confirmation(tool_name: &str) -> bool {
        CONFIRMATION_OPS.contains(&tool_name)
    }
}
