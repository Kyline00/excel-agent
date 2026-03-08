import { useState, useEffect } from "react";
import { saveAppSettings } from "../lib/invoke";
import type { AppSettings } from "../types";
import { X, Key, Cpu, Globe } from "lucide-react";

interface Props {
  settings: AppSettings;
  setSettings: (s: AppSettings) => void;
  onClose: () => void;
}

export function SettingsDialog({ settings, setSettings, onClose }: Props) {
  const [local, setLocal] = useState({ ...settings });
  const [saving, setSaving] = useState(false);

  // 每次打开弹窗时用当前 settings 同步本地状态，避免沿用旧数据
  useEffect(() => {
    setLocal({ ...settings });
  }, [settings.apiKey, settings.model, settings.language]);

  const save = async () => {
    setSaving(true);
    try {
      await saveAppSettings(local);
      setSettings(local);
      onClose();
    } catch (e) {
      console.error("保存设置失败:", e);
      alert("保存设置失败: " + (e instanceof Error ? e.message : String(e)));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/30 backdrop-blur-sm animate-fade-in" onClick={onClose}>
      <div className="bg-white rounded-2xl shadow-2xl w-[480px] max-h-[80vh] overflow-hidden animate-slide-up" onClick={(e) => e.stopPropagation()}>
        <div className="flex items-center justify-between px-6 py-4 border-b border-slate-200">
          <h2 className="text-sm font-semibold">设置 / Settings</h2>
          <button type="button" onClick={onClose} className="p-1 hover:bg-slate-100 rounded-lg"><X size={16} /></button>
        </div>
        <div className="p-6 space-y-5">
          {/* API Key */}
          <div className="space-y-2">
            <label className="text-xs font-medium text-ink flex items-center gap-1.5">
              <Key size={13} className="text-brand-500" /> Qwen API Key
            </label>
            <input
              type="password"
              value={local.apiKey}
              onChange={(e) => setLocal({ ...local, apiKey: e.target.value })}
              placeholder="sk-..."
              className="input-base"
            />
            <p className="text-[10px] text-ink-faint">密钥仅存储在本地，不会上传到任何服务器</p>
          </div>

          {/* Model */}
          <div className="space-y-2">
            <label className="text-xs font-medium text-ink flex items-center gap-1.5">
              <Cpu size={13} className="text-brand-500" /> 模型选择
            </label>
            <div className="flex gap-2">
              {(["qwen-max", "qwen-plus"] as const).map((m) => (
                <button
                  key={m}
                  type="button"
                  onMouseDown={(e) => { e.preventDefault(); setLocal((prev) => ({ ...prev, model: m })); }}
                  className={`flex-1 px-3 py-2.5 rounded-lg text-xs font-medium border transition-all select-none
                    ${local.model === m
                      ? "bg-brand-50 border-brand-300 text-brand-700"
                      : "bg-white border-slate-200 text-ink-muted hover:border-slate-300"}`}
                >
                  {m}
                  <span className="block text-[10px] mt-0.5 opacity-60">
                    {m === "qwen-max" ? "最高质量" : "更快速度"}
                  </span>
                </button>
              ))}
            </div>
          </div>

          {/* Language */}
          <div className="space-y-2">
            <label className="text-xs font-medium text-ink flex items-center gap-1.5">
              <Globe size={13} className="text-brand-500" /> 界面语言
            </label>
            <div className="flex gap-2">
              {([["zh", "中文"], ["en", "English"]] as const).map(([k, label]) => (
                <button
                  key={k}
                  type="button"
                  onMouseDown={(e) => { e.preventDefault(); setLocal((prev) => ({ ...prev, language: k as "zh" | "en" })); }}
                  className={`flex-1 px-3 py-2 rounded-lg text-xs font-medium border transition-all select-none
                    ${local.language === k
                      ? "bg-brand-50 border-brand-300 text-brand-700"
                      : "bg-white border-slate-200 text-ink-muted"}`}
                >
                  {label}
                </button>
              ))}
            </div>
          </div>
        </div>
        <div className="px-6 py-4 border-t border-slate-200 flex justify-end gap-2">
          <button type="button" onClick={onClose} className="btn-ghost text-xs" disabled={saving}>取消</button>
          <button type="button" onClick={save} className="btn-primary text-xs" disabled={saving}>
            {saving ? "保存中…" : "保存设置"}
          </button>
        </div>
      </div>
    </div>
  );
}
