import { useState, useEffect } from "react";
import { getFinancePrompts } from "../lib/invoke";
import type { FinancePrompt, ChatMessage } from "../types";
import { X, FileText, Send } from "lucide-react";

interface Props {
  currentFile: string | null;
  addMessage: (msg: Omit<ChatMessage, "id" | "timestamp">) => void;
  onClose: () => void;
}

const TEMPLATES = [
  { key: "monthly_close", name: "月末结账", icon: "📋" },
  { key: "budget_variance", name: "预算执行分析", icon: "📊" },
  { key: "ap_aging", name: "应付账龄", icon: "📅" },
  { key: "cash_flow", name: "现金流量表", icon: "💰" },
  { key: "fixed_assets", name: "固定资产折旧", icon: "🏭" },
];

export function TemplateManager({ currentFile, addMessage, onClose }: Props) {
  const [prompts, setPrompts] = useState<FinancePrompt[]>([]);

  useEffect(() => {
    getFinancePrompts().then(setPrompts).catch(console.error);
  }, []);

  const usePrompt = (key: string) => {
    const prompt = prompts.find((p) => p.key === key);
    if (prompt) {
      addMessage({ role: "system", content: `💡 已加载模板指令：\n${prompt.zh}` });
    }
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/30 backdrop-blur-sm animate-fade-in" onClick={onClose}>
      <div className="bg-white rounded-2xl shadow-2xl w-[520px] max-h-[70vh] flex flex-col animate-slide-up" onClick={(e) => e.stopPropagation()}>
        <div className="flex items-center justify-between px-6 py-4 border-b">
          <h2 className="text-sm font-semibold">财务模板 / Templates</h2>
          <button onClick={onClose} className="p-1 hover:bg-slate-100 rounded-lg"><X size={16} /></button>
        </div>
        <div className="flex-1 overflow-auto p-4 space-y-2">
          {TEMPLATES.map((t) => {
            const prompt = prompts.find((p) => p.key === t.key);
            return (
              <div key={t.key} className="border border-slate-200 rounded-xl p-4 hover:border-brand-300 hover:bg-brand-50/30 transition-all group">
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-2">
                    <span className="text-lg">{t.icon}</span>
                    <span className="text-sm font-medium">{t.name}</span>
                  </div>
                  <button
                    onClick={() => usePrompt(t.key)}
                    className="btn-ghost text-[11px] flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity"
                  >
                    <Send size={12} /> 使用
                  </button>
                </div>
                {prompt && (
                  <p className="text-[11px] text-ink-muted mt-2 leading-relaxed">{prompt.zh}</p>
                )}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
