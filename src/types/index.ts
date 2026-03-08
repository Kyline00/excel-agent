export interface AgentStep {
  step_num: number;
  thought: string;
  action: string;
  params: Record<string, any>;
  observation: string;
  success: boolean;
}

export interface AgentState {
  file_path: string;
  instruction: string;
  steps: AgentStep[];
  is_complete: boolean;
  final_answer: string;
  error: string | null;
  /** 本轮上下文摘要（已读取的工作表、表头），供下一轮历史使用 */
  context_summary?: string;
}

export interface SheetPreview {
  headers: string[];
  rows: string[][];
  sheet_names: string[];
}

export interface AuditLog {
  timestamp: string;
  tool_name: string;
  file_path: string;
  status: string;
  instruction: string;
  result: string;
}

export interface ChatMessage {
  id: string;
  role: "user" | "assistant" | "error" | "system";
  content: string;
  timestamp: Date;
  steps?: AgentStep[];
  /** 上一轮上下文摘要（工作表、表头等），传入下一轮历史 */
  contextSummary?: string;
}

export interface FinancePrompt {
  key: string;
  zh: string;
  en: string;
}

export interface AppSettings {
  apiKey: string;
  model: "qwen-max" | "qwen-plus";
  language: "zh" | "en";
}

// ─── 对话历史（传入后端） ──────────────────────────────────────
export interface ConversationTurn {
  role: "user" | "assistant";
  content: string;
}

// ─── 最近文件 ──────────────────────────────────────────────────
export interface RecentFile {
  id: number;
  file_path: string;
  file_name: string;
  last_opened: string;
  open_count: number;
}
