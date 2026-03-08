use rusqlite::{Connection, params};
use sha2::{Sha256, Digest};
use chrono::{Utc, Duration};
use rand::Rng;

pub struct SecurityManager {
    conn: Connection,
    session_user: Option<String>,
    session_role: Option<String>,
    session_expiry: Option<chrono::DateTime<Utc>>,
}

const ROLES: &[(&str, u8)] = &[("admin", 3), ("finance_manager", 2), ("finance_staff", 1)];
const ROLE_OPS: &[(&str, &str)] = &[
    ("delete_rows_columns", "finance_manager"),
    ("export_to_pdf", "finance_staff"),
    ("apply_template", "finance_staff"),
];

impl SecurityManager {
    pub fn new(db_path: &str) -> Result<Self, String> {
        let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS users (
                username TEXT PRIMARY KEY,
                password_hash TEXT NOT NULL,
                salt TEXT NOT NULL DEFAULT '',
                role TEXT NOT NULL,
                created_at TEXT
            );
            CREATE TABLE IF NOT EXISTS audit_log (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT, username TEXT, action TEXT,
                file_path TEXT, details TEXT, status TEXT
            );"
        ).map_err(|e| e.to_string())?;

        Ok(Self { conn, session_user: None, session_role: None, session_expiry: None })
    }

    fn hash_password(password: &str, salt: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(format!("{}:{}", salt, password));
        // Multiple rounds for security
        let mut result = hasher.finalize();
        for _ in 0..10000 {
            let mut h = Sha256::new();
            h.update(&result);
            h.update(salt.as_bytes());
            result = h.finalize();
        }
        hex::encode(result)
    }

    pub fn create_user(&mut self, username: &str, password: &str, role: &str) -> Result<bool, String> {
        if !ROLES.iter().any(|(r, _)| *r == role) {
            return Err(format!("无效角色: {}", role));
        }
        let salt: String = rand::thread_rng()
            .sample_iter(&rand::distributions::Alphanumeric)
            .take(32).map(char::from).collect();
        let hash = Self::hash_password(password, &salt);

        self.conn.execute(
            "INSERT INTO users (username, password_hash, salt, role, created_at) VALUES (?1,?2,?3,?4,?5)",
            params![username, hash, salt, role, Utc::now().to_rfc3339()],
        ).map_err(|e| e.to_string())?;
        Ok(true)
    }

    pub fn login(&mut self, username: &str, password: &str) -> bool {
        let result: Result<(String, String, String), _> = self.conn.query_row(
            "SELECT password_hash, salt, role FROM users WHERE username=?1",
            params![username],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        );
        match result {
            Ok((expected_hash, salt, role)) => {
                let actual = Self::hash_password(password, &salt);
                if actual == expected_hash {
                    self.session_user = Some(username.to_string());
                    self.session_role = Some(role);
                    self.session_expiry = Some(Utc::now() + Duration::hours(8));
                    true
                } else { false }
            }
            Err(_) => false,
        }
    }

    pub fn is_session_valid(&self) -> bool {
        match (&self.session_user, &self.session_expiry) {
            (Some(_), Some(exp)) => Utc::now() < *exp,
            _ => false,
        }
    }

    pub fn check_permission(&self, operation: &str) -> bool {
        if !self.is_session_valid() { return true; } // No auth = allow (dev mode)
        let role = self.session_role.as_deref().unwrap_or("finance_staff");
        let user_level = ROLES.iter().find(|(r, _)| *r == role).map(|(_, l)| *l).unwrap_or(1);
        let required_role = ROLE_OPS.iter().find(|(op, _)| *op == operation)
            .map(|(_, r)| *r).unwrap_or("finance_staff");
        let required_level = ROLES.iter().find(|(r, _)| *r == required_role).map(|(_, l)| *l).unwrap_or(1);
        user_level >= required_level
    }
}
