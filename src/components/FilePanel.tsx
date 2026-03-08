import { useState, useEffect } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  getRecentFiles,
  recordFileOpen,
  removeRecentFile,
  readExcelPreview,
} from "../lib/invoke";
import type { SheetPreview, RecentFile } from "../types";
import { FolderOpen, FileSpreadsheet, Clock } from "lucide-react";

interface Props {
  currentFile: string | null;
  setCurrentFile: (f: string | null) => void;
  setPreview: (p: SheetPreview | null) => void;
  onFileChange?: () => void;
}

function formatDate(isoStr: string): string {
  const d = new Date(isoStr);
  const now = new Date();
  const diffMs = now.getTime() - d.getTime();
  const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24));
  if (diffDays === 0) return "今天";
  if (diffDays === 1) return "昨天";
  if (diffDays < 7) return `${diffDays} 天前`;
  return d.toLocaleDateString("zh-CN");
}

export function FilePanel({ currentFile, setCurrentFile, setPreview, onFileChange }: Props) {
  const [recentFiles, setRecentFiles] = useState<RecentFile[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadRecentFiles();
  }, []);

  const loadRecentFiles = async () => {
    try {
      const files = await getRecentFiles();
      setRecentFiles(files);
    } catch (err) {
      console.error("Failed to load recent files:", err);
    }
  };

  const activateFile = async (pathStr: string) => {
    try {
      setLoading(true);
      onFileChange?.();
      await recordFileOpen(pathStr);
      const preview = await readExcelPreview(pathStr);
      setCurrentFile(pathStr);
      setPreview(preview);
      await loadRecentFiles();
    } catch (e) {
      console.error("打开文件失败:", e);
      alert("打开文件失败: " + (e instanceof Error ? e.message : String(e)));
    } finally {
      setLoading(false);
    }
  };

  const openFile = async () => {
    try {
      const path = await open({
        filters: [{ name: "Excel", extensions: ["xlsx", "xls"] }],
      });
      const pathStr = Array.isArray(path) ? path[0] : path;
      if (pathStr) await activateFile(pathStr);
    } catch (e) {
      console.error("打开文件失败:", e);
      alert("打开文件失败: " + (e instanceof Error ? e.message : String(e)));
    }
  };

  const handleRemoveRecent = async (e: React.MouseEvent, filePath: string) => {
    e.stopPropagation();
    try {
      await removeRecentFile(filePath);
      await loadRecentFiles();
    } catch (err) {
      console.error("移除最近文件失败:", err);
    }
  };

  const fileName = currentFile?.split(/[/\\]/).pop() ?? null;

  return (
    <div className="glass-panel h-full flex flex-col p-3 gap-3">
      <div className="flex items-center gap-2">
        <FolderOpen size={16} className="text-brand-600" />
        <span className="text-xs font-semibold text-ink">选择文件</span>
      </div>

      <button
        onClick={openFile}
        disabled={loading}
        className="btn-primary text-sm w-full flex items-center justify-center gap-2"
      >
        <FileSpreadsheet size={15} />
        {loading ? "加载中..." : "打开 Excel 文件"}
      </button>

      {fileName && (
        <div className="px-3 py-2 bg-brand-50 border border-brand-200/60 rounded-lg">
          <p className="text-xs text-brand-700 font-medium truncate">{fileName}</p>
          <p className="text-[10px] text-brand-500 truncate mt-0.5">{currentFile}</p>
        </div>
      )}

      <div className="flex-1 min-h-0 flex flex-col gap-1.5">
        <div className="flex items-center gap-1.5 text-xs text-ink-muted">
          <Clock size={12} /> 最近文件
        </div>
        {recentFiles.length === 0 ? (
          <div className="text-[11px] text-ink-faint text-center py-4">暂无最近文件</div>
        ) : (
          <div className="flex-1 overflow-y-auto space-y-1">
            {recentFiles.map((file) => (
              <div
                key={file.id}
                onClick={() => activateFile(file.file_path)}
                className={`group flex items-center justify-between px-2 py-1.5 rounded-md cursor-pointer transition-colors text-[11px] ${
                  currentFile === file.file_path
                    ? "bg-brand-50 border border-brand-200/60"
                    : "hover:bg-surface-hover text-ink-muted hover:text-ink"
                }`}
              >
                <div className="flex-1 min-w-0 mr-2 truncate">
                  <div className="font-medium truncate" title={file.file_path}>
                    {file.file_name}
                  </div>
                  <div className="text-ink-faint mt-0.5">
                    {formatDate(file.last_opened)}
                    {file.open_count > 1 && ` · 打开 ${file.open_count} 次`}
                  </div>
                </div>
                <button
                  onClick={(e) => handleRemoveRecent(e, file.file_path)}
                  className="hidden group-hover:block text-ink-faint hover:text-red-500 flex-shrink-0 p-0.5"
                  title="从列表移除"
                >
                  ✕
                </button>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
