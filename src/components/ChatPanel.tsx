import { useState, useRef, useEffect } from "react";
import { executeInstruction, readExcelPreview } from "../lib/invoke";
import type { AppSettings, ChatMessage, SheetPreview, AgentStep, ConversationTurn } from "../types";

const MAX_HISTORY_TURNS = 8;
import { Send, Loader2, Sparkles, User, Bot } from "lucide-react";

/** 将内容按 Markdown 表格与普通文本分段，用于对话中 HTML 表格渲染 */
function parseContentWithTables(
  content: string
): Array<{ type: "text"; value: string } | { type: "table"; rows: string[][] }> {
  const lines = content.split(/\r?\n/);
  const result: Array<{ type: "text"; value: string } | { type: "table"; rows: string[][] }> = [];
  let textBuffer: string[] = [];
  let tableRows: string[][] = [];

  const flushText = () => {
    if (textBuffer.length) {
      result.push({ type: "text", value: textBuffer.join("\n") });
      textBuffer = [];
    }
  };
  const flushTable = () => {
    if (tableRows.length) {
      result.push({ type: "table", rows: tableRows });
      tableRows = [];
    }
  };

  const isTableLine = (line: string) => /^\|.+\|$/.test(line.trim());
  const parseTableRow = (line: string) =>
    line
      .split("|")
      .slice(1, -1)
      .map((s) => s.trim());

  for (const line of lines) {
    if (isTableLine(line)) {
      flushText();
      const cells = parseTableRow(line);
      if (cells.every((c) => /^-+$/.test(c))) continue; // 跳过分隔行 |---||---|
      tableRows.push(cells);
    } else {
      flushTable();
      textBuffer.push(line);
    }
  }
  flushText();
  flushTable();
  return result;
}

/** 对话中带表格的消息内容渲染 */
function MessageContentWithTables({ content, className }: { content: string; className?: string }) {
  const segments = parseContentWithTables(content);
  return (
    <div className={className}>
      {segments.map((seg, i) =>
        seg.type === "text" ? (
          <p key={i} className="text-sm whitespace-pre-wrap">
            {seg.value}
          </p>
        ) : (
          <div key={i} className="overflow-x-auto my-2 rounded-lg border border-slate-200 bg-white">
            <table className="w-full text-xs border-collapse min-w-[200px]">
              <thead>
                <tr>
                  {seg.rows[0]?.map((h, j) => (
                    <th
                      key={j}
                      className="px-2 py-1.5 bg-slate-100 text-left font-medium text-ink-muted border border-slate-200 whitespace-nowrap"
                    >
                      {h || `列${j + 1}`}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {seg.rows.slice(1).map((row, ri) => (
                  <tr key={ri} className="hover:bg-slate-50/50">
                    {row.map((cell, ci) => (
                      <td
                        key={ci}
                        className="px-2 py-1 border border-slate-200/60 truncate max-w-[180px]"
                        title={cell}
                      >
                        {cell}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )
      )}
    </div>
  );
}

interface Props {
  settings: AppSettings;
  currentFile: string | null;
  messages: ChatMessage[];
  addMessage: (msg: Omit<ChatMessage, "id" | "timestamp">) => void;
  isProcessing: boolean;
  setIsProcessing: (b: boolean) => void;
  setPreview: (p: SheetPreview | null) => void;
  onSteps: (steps: AgentStep[]) => void;
}

export function ChatPanel({
  settings, currentFile, messages, addMessage,
  isProcessing, setIsProcessing, setPreview, onSteps,
}: Props) {
  const [input, setInput] = useState("");
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    scrollRef.current?.scrollTo({ top: scrollRef.current.scrollHeight, behavior: "smooth" });
  }, [messages]);

  const send = async () => {
    if (!input.trim() || !currentFile || isProcessing) return;
    if (!settings.apiKey) {
      addMessage({ role: "error", content: "请先在设置中配置 API Key" });
      return;
    }

    const instruction = input.trim();
    setInput("");
    addMessage({ role: "user", content: instruction });
    setIsProcessing(true);

    const conversationHistory: ConversationTurn[] = messages
      .filter((m) => m.role === "user" || m.role === "assistant")
      .filter((m) => m.content && m.content.trim() !== "")
      .slice(-MAX_HISTORY_TURNS * 2)
      .map((m) => {
        const content =
          m.role === "assistant" && m.contextSummary
            ? m.content + "\n[上下文: " + m.contextSummary + "]"
            : m.content;
        return { role: m.role as "user" | "assistant", content };
      });

    try {
      const state = await executeInstruction({
        instruction,
        filePath: currentFile,
        apiKey: settings.apiKey,
        model: settings.model,
        conversationHistory,
      });
      if (state.steps.length > 0) onSteps(state.steps);

      if (state.is_complete) {
        addMessage({
          role: "assistant",
          content: state.final_answer,
          steps: state.steps,
          contextSummary: state.context_summary ?? undefined,
        });
      } else if (state.error) {
        addMessage({ role: "error", content: state.error });
      }

      // Refresh preview
      try {
        const p = await readExcelPreview(currentFile);
        setPreview(p);
      } catch {}
    } catch (e: any) {
      addMessage({ role: "error", content: String(e) });
    } finally {
      setIsProcessing(false);
    }
  };

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); send(); }
  };

  return (
    <div className="glass-panel h-full flex flex-col">
      {/* Header */}
      <div className="flex-none px-4 py-3 border-b border-slate-200/60 flex items-center gap-2">
        <Sparkles size={16} className="text-brand-500" />
        <span className="text-xs font-semibold text-ink">智能对话</span>
        {!currentFile && (
          <span className="text-[10px] text-amber-600 bg-amber-50 px-2 py-0.5 rounded-full ml-auto">
            请先选择文件
          </span>
        )}
      </div>

      {/* Messages */}
      <div ref={scrollRef} className="flex-1 overflow-y-auto px-4 py-3 space-y-3">
        {messages.length === 0 && (
          <div className="flex flex-col items-center justify-center h-full text-center gap-3 opacity-50">
            <Bot size={40} className="text-ink-faint" />
            <p className="text-sm text-ink-muted">输入自然语言指令，AI将自动操作Excel</p>
            <p className="text-xs text-ink-faint">例如：请计算A列的合计并写入A21单元格</p>
          </div>
        )}
        {messages.map((msg) => (
          <div key={msg.id} className={`flex ${msg.role === "user" ? "justify-end" : "justify-start"} animate-slide-up`}>
            {msg.role === "user" ? (
              <div className="chat-bubble-user">
                <p className="text-sm whitespace-pre-wrap">{msg.content}</p>
              </div>
            ) : msg.role === "error" ? (
              <div className="mr-auto max-w-[80%] bg-red-50 text-red-700 px-4 py-3 rounded-2xl rounded-bl-md border border-red-200/60">
                <p className="text-sm whitespace-pre-wrap">{msg.content}</p>
              </div>
            ) : (
              <div className="chat-bubble-ai">
                <MessageContentWithTables content={msg.content} className="text-sm" />
                {msg.steps && msg.steps.length > 0 && (
                  <div className="mt-2 pt-2 border-t border-slate-200/60 space-y-1">
                    {msg.steps.map((s) => (
                      <p key={s.step_num} className="text-[11px] text-ink-muted font-mono">
                        <span className={s.success ? "text-emerald-600" : "text-red-500"}>●</span>{" "}
                        步骤{s.step_num}: {s.action}
                      </p>
                    ))}
                  </div>
                )}
              </div>
            )}
          </div>
        ))}
        {isProcessing && (
          <div className="flex justify-start animate-fade-in">
            <div className="chat-bubble-ai flex items-center gap-2">
              <Loader2 size={14} className="animate-spin text-brand-500" />
              <span className="text-sm text-ink-muted">AI 正在处理...</span>
            </div>
          </div>
        )}
      </div>

      {/* Input */}
      <div className="flex-none p-3 border-t border-slate-200/60">
        <div className="flex gap-2">
          <textarea
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={onKeyDown}
            placeholder={currentFile ? "输入指令，例如：请将B列数值乘以1.13写入C列..." : "请先在左侧选择或打开一个 Excel 文件"}
            className="input-base resize-none h-[52px] text-sm"
            disabled={isProcessing}
          />
          <button
            onClick={send}
            disabled={isProcessing || !input.trim() || !currentFile}
            className="btn-primary flex-none px-4"
          >
            {isProcessing ? <Loader2 size={16} className="animate-spin" /> : <Send size={16} />}
          </button>
        </div>
      </div>
    </div>
  );
}
