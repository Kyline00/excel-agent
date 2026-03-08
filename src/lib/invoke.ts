import { invoke } from "@tauri-apps/api/core";
import type { AgentState, SheetPreview, AuditLog, FinancePrompt, ConversationTurn, RecentFile, AppSettings } from "../types";

export interface ExecuteInstructionRequest {
  instruction: string;
  filePath: string;
  apiKey: string;
  model: string;
  conversationHistory: ConversationTurn[];
}

export async function executeInstruction(req: ExecuteInstructionRequest): Promise<AgentState> {
  return invoke("execute_instruction", {
    req: {
      instruction: req.instruction,
      file_path: req.filePath,
      api_key: req.apiKey,
      model: req.model,
      conversation_history: req.conversationHistory,
    },
  });
}

export async function rollbackFile(filePath: string): Promise<string> {
  return invoke("rollback_file", { filePath });
}

export async function readExcelPreview(
  filePath: string, sheet?: string, maxRows?: number
): Promise<SheetPreview> {
  return invoke("read_excel_preview", { filePath, sheet, maxRows });
}

export async function getAuditLogs(limit?: number): Promise<AuditLog[]> {
  return invoke("get_audit_logs", { limit });
}

export async function getFinancePrompts(): Promise<FinancePrompt[]> {
  return invoke("get_finance_prompts");
}

export async function getFinanceGlossary(): Promise<Record<string, string>> {
  return invoke("get_finance_glossary");
}

export async function getFileVersions(filePath: string): Promise<any[]> {
  return invoke("get_file_versions", { filePath });
}

export async function loginUser(username: string, password: string): Promise<boolean> {
  return invoke("login", { username, password });
}

export async function createUser(username: string, password: string, role: string): Promise<boolean> {
  return invoke("create_user", { username, password, role });
}

// ─── 最近文件 ────────────────────────────────────────────────────
export function getRecentFiles(): Promise<RecentFile[]> {
  return invoke("get_recent_files");
}

export function recordFileOpen(filePath: string): Promise<void> {
  return invoke("record_file_open", { filePath });
}

export function removeRecentFile(filePath: string): Promise<void> {
  return invoke("remove_recent_file", { filePath });
}

// ─── 应用设置（API Key 等本地持久化）───────────────────────────────────
export function getAppSettings(): Promise<AppSettings> {
  return invoke("get_app_settings");
}

export function saveAppSettings(settings: AppSettings): Promise<void> {
  return invoke("save_app_settings", {
    apiKey: settings.apiKey,
    model: settings.model,
    language: settings.language,
  });
}
