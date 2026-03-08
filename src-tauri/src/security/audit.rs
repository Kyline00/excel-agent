use rusqlite::{Connection, params};
use serde_json::{json, Value};
use chrono::Utc;

pub struct AuditLogger {
    conn: Connection,
}

impl AuditLogger {
    pub fn new(db_path: &str) -> Result<Self, String> {
        let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS tool_calls (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                instruction TEXT,
                tool_name TEXT NOT NULL,
                params TEXT,
                result TEXT,
                file_path TEXT,
                status TEXT
            )", [],
        ).map_err(|e| e.to_string())?;
        Ok(Self { conn })
    }

    pub fn log_tool_call(
        &mut self, instruction: &str, tool_name: &str,
        params: &Value, result: &str, file_path: &str, status: &str,
    ) -> Result<(), String> {
        self.conn.execute(
            "INSERT INTO tool_calls (timestamp, instruction, tool_name, params, result, file_path, status) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                Utc::now().to_rfc3339(),
                &instruction[..instruction.len().min(2000)],
                tool_name,
                serde_json::to_string(params).unwrap_or_default(),
                &result[..result.len().min(5000)],
                file_path,
                status,
            ],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_recent_logs(&self, limit: usize) -> Result<Vec<Value>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT timestamp, tool_name, file_path, status, instruction, result FROM tool_calls ORDER BY id DESC LIMIT ?1"
        ).map_err(|e| e.to_string())?;

        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(json!({
                "timestamp": row.get::<_, String>(0)?,
                "tool_name": row.get::<_, String>(1)?,
                "file_path": row.get::<_, String>(2)?,
                "status": row.get::<_, String>(3)?,
                "instruction": row.get::<_, String>(4)?,
                "result": row.get::<_, String>(5)?,
            }))
        }).map_err(|e| e.to_string())?;

        let mut result = Vec::new();
        for row in rows {
            if let Ok(v) = row { result.push(v); }
        }
        Ok(result)
    }
}
