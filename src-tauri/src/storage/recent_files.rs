use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use chrono::Utc;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RecentFile {
    pub id: i64,
    pub file_path: String,
    pub file_name: String,
    pub last_opened: String,
    pub open_count: i64,
}

pub struct RecentFilesManager {
    db_path: String,
}

impl RecentFilesManager {
    pub fn new(db_path: &str) -> Self {
        Self { db_path: db_path.to_string() }
    }

    fn connect(&self) -> Result<Connection, String> {
        Connection::open(&self.db_path).map_err(|e| format!("DB connection error: {}", e))
    }

    pub fn record_open(&self, file_path: &str) -> Result<(), String> {
        let conn = self.connect()?;
        let file_name = std::path::Path::new(file_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO recent_files (file_path, file_name, last_opened, open_count)
             VALUES (?1, ?2, ?3, 1)
             ON CONFLICT(file_path) DO UPDATE SET
               last_opened = excluded.last_opened,
               open_count  = open_count + 1,
               file_name   = excluded.file_name",
            params![file_path, file_name, now],
        ).map_err(|e| format!("record_open error: {}", e))?;
        Ok(())
    }

    pub fn get_recent(&self, limit: usize) -> Result<Vec<RecentFile>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, file_path, file_name, last_opened, open_count
                 FROM recent_files
                 ORDER BY last_opened DESC
                 LIMIT ?1",
            )
            .map_err(|e| format!("prepare error: {}", e))?;
        let files = stmt
            .query_map(params![limit as i64], |row| {
                Ok(RecentFile {
                    id: row.get(0)?,
                    file_path: row.get(1)?,
                    file_name: row.get(2)?,
                    last_opened: row.get(3)?,
                    open_count: row.get(4)?,
                })
            })
            .map_err(|e| format!("query error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();
        Ok(files)
    }

    pub fn remove(&self, file_path: &str) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute("DELETE FROM recent_files WHERE file_path = ?1", params![file_path])
            .map_err(|e| format!("remove error: {}", e))?;
        Ok(())
    }
}
