import { useState } from "react";
import { rollbackFile, readExcelPreview } from "../lib/invoke";
import type { AgentStep, SheetPreview } from "../types";
import { ScrollText, Undo2, Table2, ChevronDown } from "lucide-react";

interface Props {
  steps: AgentStep[];
  preview: SheetPreview | null;
  currentFile: string | null;
  setPreview: (p: SheetPreview | null) => void;
}

export function LogPanel({ steps, preview, currentFile, setPreview }: Props) {
  const [activeTab, setActiveTab] = useState<"log" | "preview">("log");
  const [selectedSheet, setSelectedSheet] = useState<string>("");

  const handleRollback = async () => {
    if (!currentFile) return;
    try {
      await rollbackFile(currentFile);
      const p = await readExcelPreview(currentFile);
      setPreview(p);
    } catch (e) {
      console.error("Rollback failed:", e);
    }
  };

  const switchSheet = async (sheet: string) => {
    if (!currentFile) return;
    setSelectedSheet(sheet);
    try {
      const p = await readExcelPreview(currentFile, sheet);
      setPreview(p);
    } catch {}
  };

  return (
    <div className="glass-panel h-full flex flex-col">
      {/* Tabs */}
      <div className="flex-none flex border-b border-slate-200/60">
        <button
          onClick={() => setActiveTab("log")}
          className={`flex-1 px-3 py-2.5 text-xs font-medium transition-colors flex items-center justify-center gap-1.5
            ${activeTab === "log" ? "text-brand-600 border-b-2 border-brand-500" : "text-ink-muted hover:text-ink"}`}
        >
          <ScrollText size={13} /> 操作日志
        </button>
        <button
          onClick={() => setActiveTab("preview")}
          className={`flex-1 px-3 py-2.5 text-xs font-medium transition-colors flex items-center justify-center gap-1.5
            ${activeTab === "preview" ? "text-brand-600 border-b-2 border-brand-500" : "text-ink-muted hover:text-ink"}`}
        >
          <Table2 size={13} /> 数据预览
        </button>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-y-auto p-3">
        {activeTab === "log" ? (
          <div className="space-y-1.5">
            {steps.length === 0 && (
              <p className="text-xs text-ink-faint text-center py-8">暂无操作记录</p>
            )}
            {steps.map((s, i) => (
              <div key={i} className={`px-2.5 py-2 rounded-lg text-[11px] font-mono border
                ${s.success ? "bg-emerald-50/50 border-emerald-200/60 text-emerald-800" : "bg-red-50/50 border-red-200/60 text-red-700"}`}>
                <span className="font-semibold">#{s.step_num}</span> {s.action}
                <div className="text-[10px] opacity-70 mt-0.5 truncate">
                  {JSON.stringify(s.params).slice(0, 80)}
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div>
            {/* Sheet selector */}
            {preview && preview.sheet_names.length > 1 && (
              <div className="mb-2">
                <select
                  value={selectedSheet}
                  onChange={(e) => switchSheet(e.target.value)}
                  className="input-base text-xs py-1.5"
                >
                  {preview.sheet_names.map((s) => (
                    <option key={s} value={s}>{s}</option>
                  ))}
                </select>
              </div>
            )}
            {preview ? (
              <div className="overflow-auto max-h-[calc(100vh-220px)]">
                <table className="w-full text-[11px] border-collapse">
                  <thead>
                    <tr>
                      {preview.headers.map((h, i) => (
                        <th key={i} className="px-2 py-1.5 bg-slate-100 text-left font-medium text-ink-muted border border-slate-200 whitespace-nowrap">
                          {h || `Col${i + 1}`}
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {preview.rows.slice(0, 50).map((row, ri) => (
                      <tr key={ri} className="hover:bg-blue-50/30">
                        {row.map((cell, ci) => (
                          <td key={ci} className="px-2 py-1 border border-slate-200/60 truncate max-w-[120px]">
                            {cell}
                          </td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
                {preview.rows.length > 50 && (
                  <p className="text-[10px] text-ink-faint text-center mt-2">
                    显示前50行 / 共{preview.rows.length}行
                  </p>
                )}
              </div>
            ) : (
              <p className="text-xs text-ink-faint text-center py-8">打开文件后显示预览</p>
            )}
          </div>
        )}
      </div>

      {/* Rollback button */}
      <div className="flex-none p-3 border-t border-slate-200/60">
        <button
          onClick={handleRollback}
          disabled={!currentFile}
          className="w-full btn-ghost text-xs flex items-center justify-center gap-1.5 border border-slate-200 disabled:opacity-40"
        >
          <Undo2 size={13} /> 撤销上次操作
        </button>
      </div>
    </div>
  );
}
