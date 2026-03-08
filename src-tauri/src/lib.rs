pub mod api;
pub mod agent;
pub mod tools;
pub mod security;
pub mod excel;
pub mod finance;
pub mod storage;

use std::sync::Mutex;
use tauri::State;
use serde::{Deserialize, Serialize};

use crate::agent::excel_agent::{ExcelAgent, AgentState};
use crate::excel::file_manager::FileManager;
use crate::security::manager::SecurityManager;
use crate::security::audit::AuditLogger;
use crate::storage::recent_files::{RecentFilesManager, RecentFile};
use crate::tools::registry::ToolRegistry;

/// Global app state shared across commands
pub struct AppState {
    pub security: Mutex<SecurityManager>,
    pub audit: Mutex<AuditLogger>,
    pub file_manager: Mutex<FileManager>,
    pub recent_files: Mutex<RecentFilesManager>,
}

// ─── Tauri Commands ────────────────────────────────────────────

#[derive(Serialize, Deserialize)]
pub struct ConversationTurn {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize)]
pub struct ExecuteRequest {
    pub instruction: String,
    pub file_path: String,
    pub api_key: String,
    pub model: String,
    #[serde(default)]
    pub conversation_history: Vec<ConversationTurn>,
}

#[tauri::command]
async fn execute_instruction(
    req: ExecuteRequest,
    state: State<'_, AppState>,
) -> Result<AgentState, String> {
    let file_path = req.file_path.clone();

    // Create backup before any modifications
    {
        let mut fm = state.file_manager.lock().map_err(|e| e.to_string())?;
        fm.create_backup(&file_path, &req.instruction)
            .map_err(|e| format!("备份失败: {}", e))?;
    }

    // Run agent
    let tool_registry = ToolRegistry::new();
    let agent = ExcelAgent::new(
        req.api_key.clone(),
        req.model.clone(),
        tool_registry,
    );

    let history: Vec<crate::api::qwen_client::ChatMessage> = req.conversation_history
        .iter()
        .map(|t| crate::api::qwen_client::ChatMessage {
            role: t.role.clone(),
            content: t.content.clone(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        })
        .collect();
    let result = agent.run(&req.instruction, &req.file_path, history).await;

    // Log to audit
    {
        let mut audit = state.audit.lock().map_err(|e| e.to_string())?;
        let status = if result.is_complete { "success" } else { "error" };
        let _ = audit.log_tool_call(
            &req.instruction,
            "session_execute",
            &serde_json::json!({"steps": result.steps.len()}),
            &result.final_answer,
            &req.file_path,
            status,
        );
    }

    Ok(result)
}

#[tauri::command]
async fn rollback_file(
    file_path: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut fm = state.file_manager.lock().map_err(|e| e.to_string())?;
    let backup = fm.rollback(&file_path, None)
        .map_err(|e| format!("回滚失败: {}", e))?;
    Ok(backup)
}

#[derive(Serialize)]
pub struct SheetPreview {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub sheet_names: Vec<String>,
}

#[tauri::command]
fn read_excel_preview(
    file_path: String,
    sheet: Option<String>,
    max_rows: Option<usize>,
) -> Result<SheetPreview, String> {
    let mr = max_rows.unwrap_or(50);
    let result = tools::read_tools::read_sheet_data(&file_path, sheet.as_deref(), None, mr)
        .map_err(|e| e.to_string())?;

    // Also get sheet names
    let book = umya_spreadsheet::reader::xlsx::read(&file_path)
        .map_err(|e| format!("无法读取文件: {}", e))?;
    let sheet_names: Vec<String> = book.get_sheet_collection()
        .iter()
        .map(|s| s.get_name().to_string())
        .collect();

    Ok(SheetPreview {
        headers: result.headers,
        rows: result.rows,
        sheet_names,
    })
}

#[tauri::command]
fn get_audit_logs(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<serde_json::Value>, String> {
    let audit = state.audit.lock().map_err(|e| e.to_string())?;
    audit.get_recent_logs(limit.unwrap_or(200)).map_err(|e| e.to_string())
}

#[tauri::command]
fn login(
    username: String,
    password: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let mut sm = state.security.lock().map_err(|e| e.to_string())?;
    Ok(sm.login(&username, &password))
}

#[tauri::command]
fn create_user(
    username: String,
    password: String,
    role: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let mut sm = state.security.lock().map_err(|e| e.to_string())?;
    sm.create_user(&username, &password, &role).map_err(|e| e.to_string())
}

#[tauri::command]
fn check_permission(
    operation: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let sm = state.security.lock().map_err(|e| e.to_string())?;
    Ok(sm.check_permission(&operation))
}

#[tauri::command]
fn desensitize_text(text: String) -> String {
    security::desensitizer::desensitize(&text)
}

#[tauri::command]
fn get_finance_prompts() -> serde_json::Value {
    serde_json::to_value(&finance::prompt_library::get_all_prompts()).unwrap_or_default()
}

#[tauri::command]
fn get_finance_glossary() -> serde_json::Value {
    serde_json::to_value(&finance::prompt_library::get_glossary()).unwrap_or_default()
}

#[tauri::command]
fn get_file_versions(
    file_path: String,
    state: State<'_, AppState>,
) -> Result<Vec<serde_json::Value>, String> {
    let fm = state.file_manager.lock().map_err(|e| e.to_string())?;
    fm.get_versions(&file_path).map_err(|e| e.to_string())
}

// ─── App Entry ─────────────────────────────────────────────────

fn init_recent_files_table(db_path: &str) -> Result<(), String> {
    let conn = rusqlite::Connection::open(db_path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS recent_files (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            file_path   TEXT    NOT NULL UNIQUE,
            file_name   TEXT    NOT NULL,
            last_opened TEXT    NOT NULL,
            open_count  INTEGER NOT NULL DEFAULT 1
        );
        CREATE INDEX IF NOT EXISTS idx_recent_files_last_opened ON recent_files(last_opened DESC);",
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn record_file_open(file_path: String, state: State<'_, AppState>) -> Result<(), String> {
    state.recent_files.lock().map_err(|e| e.to_string())?.record_open(&file_path)
}

#[tauri::command]
fn get_recent_files(state: State<'_, AppState>) -> Result<Vec<RecentFile>, String> {
    state.recent_files.lock().map_err(|e| e.to_string())?.get_recent(15)
}

#[tauri::command]
fn remove_recent_file(file_path: String, state: State<'_, AppState>) -> Result<(), String> {
    state.recent_files.lock().map_err(|e| e.to_string())?.remove(&file_path)
}

// ─── 应用设置持久化（API Key / 模型 / 语言）────────────────────────────

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSettings {
    pub api_key: String,
    pub model: String,
    pub language: String,
}

impl Default for SavedSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            model: "qwen-max".to_string(),
            language: "zh".to_string(),
        }
    }
}

fn settings_path() -> String {
    format!("{}/settings.json", dirs_data_path())
}

#[tauri::command]
fn get_app_settings() -> Result<SavedSettings, String> {
    let path = settings_path();
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return Ok(SavedSettings::default()),
    };
    let settings: SavedSettings = serde_json::from_str(&content)
        .map_err(|e| format!("解析设置失败: {}", e))?;
    Ok(settings)
}

#[tauri::command]
fn save_app_settings(api_key: String, model: String, language: String) -> Result<(), String> {
    let path = settings_path();
    let settings = SavedSettings { api_key, model, language };
    let json = serde_json::to_string_pretty(&settings)
        .map_err(|e| format!("序列化设置失败: {}", e))?;
    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {}", e))?;
    }
    std::fs::write(&path, json).map_err(|e| format!("写入设置失败: {}", e))?;
    Ok(())
}

pub fn run() {
    env_logger::init();

    let data_dir = dirs_data_path();
    std::fs::create_dir_all(&data_dir).ok();

    let db_path = format!("{}/audit.db", data_dir);
    let file_db = format!("{}/file_history.db", data_dir);

    init_recent_files_table(&db_path).expect("Failed to init recent_files table");
    let security = SecurityManager::new(&db_path).expect("Failed to init SecurityManager");
    let audit = AuditLogger::new(&db_path).expect("Failed to init AuditLogger");
    let file_manager = FileManager::new(&file_db).expect("Failed to init FileManager");
    let recent_files = RecentFilesManager::new(&db_path);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(AppState {
            security: Mutex::new(security),
            audit: Mutex::new(audit),
            file_manager: Mutex::new(file_manager),
            recent_files: Mutex::new(recent_files),
        })
        .invoke_handler(tauri::generate_handler![
            execute_instruction,
            rollback_file,
            read_excel_preview,
            get_audit_logs,
            login,
            create_user,
            check_permission,
            desensitize_text,
            get_finance_prompts,
            get_finance_glossary,
            get_file_versions,
            record_file_open,
            get_recent_files,
            remove_recent_file,
            get_app_settings,
            save_app_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn dirs_data_path() -> String {
    if let Some(dir) = dirs::data_local_dir() {
        let p = dir.join("ExcelAIAgent");
        return p.to_string_lossy().to_string();
    }
    "data".to_string()
}

// Helper: get dirs crate support
mod dirs {
    use std::path::PathBuf;
    pub fn data_local_dir() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        { std::env::var("LOCALAPPDATA").ok().map(PathBuf::from) }
        #[cfg(target_os = "macos")]
        { std::env::var("HOME").ok().map(|h| PathBuf::from(h).join("Library/Application Support")) }
        #[cfg(target_os = "linux")]
        { std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(".local/share")) }
    }
}
