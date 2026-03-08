use std::path::Path;
use std::fs;
use rusqlite::{Connection, params};
use sha2::{Sha256, Digest};
use chrono::Utc;
use serde_json::{json, Value};

pub struct FileManager {
    conn: Connection,
}

impl FileManager {
    pub fn new(db_path: &str) -> Result<Self, String> {
        if let Some(parent) = Path::new(db_path).parent() {
            fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS file_versions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                original_path TEXT NOT NULL,
                backup_path TEXT NOT NULL,
                version_num INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                file_hash TEXT NOT NULL,
                operation TEXT
            )", [],
        ).map_err(|e| e.to_string())?;
        Ok(Self { conn })
    }

    pub fn create_backup(&mut self, file_path: &str, operation: &str) -> Result<String, String> {
        let p = Path::new(file_path);
        if !p.exists() { return Err(format!("文件不存在: {}", file_path)); }

        let backup_dir = p.parent().unwrap_or(Path::new(".")).join(".backups");
        fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;

        let version = self.next_version(file_path)?;
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("xlsx");
        let backup_name = format!("{}_v{:03}.{}", stem, version, ext);
        let backup_path = backup_dir.join(&backup_name);

        fs::copy(file_path, &backup_path).map_err(|e| format!("备份失败: {}", e))?;
        let hash = self.hash_file(file_path)?;

        self.conn.execute(
            "INSERT INTO file_versions (original_path, backup_path, version_num, created_at, file_hash, operation) VALUES (?1,?2,?3,?4,?5,?6)",
            params![
                file_path,
                backup_path.to_string_lossy().to_string(),
                version,
                Utc::now().to_rfc3339(),
                hash,
                &operation[..operation.len().min(200)],
            ],
        ).map_err(|e| e.to_string())?;

        Ok(backup_path.to_string_lossy().to_string())
    }

    pub fn rollback(&mut self, file_path: &str, version: Option<i32>) -> Result<String, String> {
        let backup: String = if let Some(v) = version {
            self.conn.query_row(
                "SELECT backup_path FROM file_versions WHERE original_path=?1 AND version_num=?2",
                params![file_path, v],
                |row| row.get(0),
            ).map_err(|_| "未找到指定版本".to_string())?
        } else {
            self.conn.query_row(
                "SELECT backup_path FROM file_versions WHERE original_path=?1 ORDER BY version_num DESC LIMIT 1",
                params![file_path],
                |row| row.get(0),
            ).map_err(|_| "未找到可回滚的历史版本".to_string())?
        };

        fs::copy(&backup, file_path).map_err(|e| format!("恢复失败: {}", e))?;
        Ok(backup)
    }

    pub fn get_versions(&self, file_path: &str) -> Result<Vec<Value>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT version_num, created_at, operation, file_hash FROM file_versions WHERE original_path=?1 ORDER BY version_num DESC LIMIT 50"
        ).map_err(|e| e.to_string())?;

        let rows = stmt.query_map(params![file_path], |row| {
            Ok(json!({
                "version": row.get::<_, i32>(0)?,
                "created_at": row.get::<_, String>(1)?,
                "operation": row.get::<_, String>(2)?,
                "hash": row.get::<_, String>(3)?,
            }))
        }).map_err(|e| e.to_string())?;

        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    fn next_version(&self, file_path: &str) -> Result<i32, String> {
        let max: Option<i32> = self.conn.query_row(
            "SELECT MAX(version_num) FROM file_versions WHERE original_path=?1",
            params![file_path],
            |row| row.get(0),
        ).map_err(|e| e.to_string())?;
        Ok(max.unwrap_or(0) + 1)
    }

    fn hash_file(&self, path: &str) -> Result<String, String> {
        let data = fs::read(path).map_err(|e| e.to_string())?;
        let hash = Sha256::digest(&data);
        Ok(hex::encode(hash))
    }
}
