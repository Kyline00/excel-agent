import { useState, useEffect } from "react";
import { getAuditLogs } from "../lib/invoke";
import type { AuditLog } from "../types";
import { X, Download } from "lucide-react";

interface Props { onClose: () => void; }

export function AuditViewer({ onClose }: Props) {
  const [logs, setLogs] = useState<AuditLog[]>([]);

  useEffect(() => {
    getAuditLogs(300).then(setLogs).catch(console.error);
  }, []);

  const exportCsv = () => {
    const header = "timestamp,tool_name,file_path,status,instruction\n";
    const body = logs.map((l) =>
      `"${l.timestamp}","${l.tool_name}","${l.file_path}","${l.status}","${l.instruction?.slice(0,100)}"`
    ).join("\n");
    const blob = new Blob([header + body], { type: "text/csv" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url; a.download = "audit_log.csv"; a.click();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/30 backdrop-blur-sm animate-fade-in" onClick={onClose}>
      <div className="bg-white rounded-2xl shadow-2xl w-[900px] max-h-[80vh] flex flex-col animate-slide-up" onClick={(e) => e.stopPropagation()}>
        <div className="flex items-center justify-between px-6 py-4 border-b">
          <h2 className="text-sm font-semibold">审计日志 / Audit Log</h2>
          <div className="flex items-center gap-2">
            <button onClick={exportCsv} className="btn-ghost text-xs flex items-center gap-1"><Download size={13} /> CSV</button>
            <button onClick={onClose} className="p-1 hover:bg-slate-100 rounded-lg"><X size={16} /></button>
          </div>
        </div>
        <div className="flex-1 overflow-auto p-4">
          <table className="w-full text-xs border-collapse">
            <thead>
              <tr className="border-b border-slate-200">
                <th className="text-left py-2 px-2 font-medium text-ink-muted">时间</th>
                <th className="text-left py-2 px-2 font-medium text-ink-muted">工具</th>
                <th className="text-left py-2 px-2 font-medium text-ink-muted">文件</th>
                <th className="text-left py-2 px-2 font-medium text-ink-muted">状态</th>
                <th className="text-left py-2 px-2 font-medium text-ink-muted">指令</th>
              </tr>
            </thead>
            <tbody>
              {logs.map((l, i) => (
                <tr key={i} className="border-b border-slate-100 hover:bg-blue-50/30">
                  <td className="py-1.5 px-2 whitespace-nowrap">{l.timestamp?.slice(0, 19)}</td>
                  <td className="py-1.5 px-2 font-mono">{l.tool_name}</td>
                  <td className="py-1.5 px-2 truncate max-w-[200px]">{l.file_path?.split(/[/\\]/).pop()}</td>
                  <td className="py-1.5 px-2">
                    <span className={`px-1.5 py-0.5 rounded text-[10px] ${l.status === "success" ? "bg-emerald-100 text-emerald-700" : "bg-red-100 text-red-700"}`}>
                      {l.status}
                    </span>
                  </td>
                  <td className="py-1.5 px-2 truncate max-w-[250px]">{l.instruction}</td>
                </tr>
              ))}
              {logs.length === 0 && (
                <tr><td colSpan={5} className="text-center py-8 text-ink-faint">暂无日志记录</td></tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
