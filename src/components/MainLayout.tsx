import { useState, useRef, useEffect } from "react";
import { Panel, PanelGroup, PanelResizeHandle, ImperativePanelHandle } from "react-resizable-panels";
import { FilePanel } from "./FilePanel";
import { ChatPanel } from "./ChatPanel";
import { LogPanel } from "./LogPanel";
import { SettingsDialog } from "./SettingsDialog";
import { AuditViewer } from "./AuditViewer";
import { TemplateManager } from "./TemplateManager";
import type { AppSettings, ChatMessage, SheetPreview, AgentStep } from "../types";
import { Settings, ClipboardList, LayoutTemplate, FolderOpen, MessageSquare, LayoutList } from "lucide-react";

interface Props {
  settings: AppSettings;
  setSettings: (s: AppSettings) => void;
  currentFile: string | null;
  setCurrentFile: (f: string | null) => void;
  messages: ChatMessage[];
  setMessages: React.Dispatch<React.SetStateAction<ChatMessage[]>>;
  addMessage: (msg: Omit<ChatMessage, "id" | "timestamp">) => void;
  preview: SheetPreview | null;
  setPreview: (p: SheetPreview | null) => void;
  isProcessing: boolean;
  setIsProcessing: (b: boolean) => void;
}

function ResizeHandle({ className = "" }: { className?: string }) {
  return (
    <PanelResizeHandle
      className={`group relative w-2 flex-shrink-0 bg-transparent transition-colors hover:bg-brand-500/20 data-[resize-handle-active]:bg-brand-500/30 ${className}`}
    >
      <div className="absolute inset-y-0 left-1/2 w-0.5 -translate-x-1/2 bg-slate-200 group-hover:bg-brand-400 group-data-[resize-handle-active]:bg-brand-500 transition-colors" />
    </PanelResizeHandle>
  );
}

export function MainLayout(props: Props) {
  const [showSettings, setShowSettings] = useState(false);
  const [showAudit, setShowAudit] = useState(false);
  const [showTemplates, setShowTemplates] = useState(false);
  const [opLog, setOpLog] = useState<AgentStep[]>([]);

  const [filePanelOpen, setFilePanelOpen] = useState(true);
  const [chatPanelOpen, setChatPanelOpen] = useState(true);
  const [logPanelOpen, setLogPanelOpen] = useState(true);

  const filePanelRef = useRef<ImperativePanelHandle>(null);
  const chatPanelRef = useRef<ImperativePanelHandle>(null);
  const logPanelRef = useRef<ImperativePanelHandle>(null);

  // 唯一数据源：state -> Panel。点击按钮只改 state，这里在下一帧同步到 Panel，避免 ref 未就绪或事件顺序问题
  useEffect(() => {
    const t = setTimeout(() => {
      if (filePanelOpen) {
        filePanelRef.current?.expand();
      } else {
        filePanelRef.current?.collapse();
      }
    }, 0);
    return () => clearTimeout(t);
  }, [filePanelOpen]);

  useEffect(() => {
    const t = setTimeout(() => {
      if (chatPanelOpen) {
        chatPanelRef.current?.expand();
      } else {
        chatPanelRef.current?.collapse();
      }
    }, 0);
    return () => clearTimeout(t);
  }, [chatPanelOpen]);

  useEffect(() => {
    const t = setTimeout(() => {
      if (logPanelOpen) {
        logPanelRef.current?.expand();
      } else {
        logPanelRef.current?.collapse();
      }
    }, 0);
    return () => clearTimeout(t);
  }, [logPanelOpen]);

  const toggleFile = () => setFilePanelOpen((v) => !v);
  const toggleChat = () => setChatPanelOpen((v) => !v);
  const toggleLog = () => setLogPanelOpen((v) => !v);

  return (
    <div className="h-screen flex flex-col bg-gradient-to-br from-slate-50 via-white to-blue-50/30 overflow-hidden">
      <header className="flex-none h-12 flex items-center justify-between px-4 border-b border-slate-200/80 bg-white/70 backdrop-blur-sm shrink-0">
        <div className="flex items-center gap-2">
          <div className="w-7 h-7 rounded-lg bg-gradient-to-br from-brand-500 to-brand-700 flex items-center justify-center">
            <span className="text-white text-xs font-bold">AI</span>
          </div>
          <h1 className="text-sm font-semibold text-ink">Excel AI 助手</h1>
          <span className="text-[10px] text-ink-faint bg-slate-100 px-1.5 py-0.5 rounded-full">v1.0</span>
        </div>

        <div className="flex items-center gap-0.5 border border-slate-200/80 rounded-lg p-0.5 bg-slate-50/80" role="group" aria-label="视图切换">
          <button
            type="button"
            title="文件 / 最近打开"
            aria-pressed={filePanelOpen}
            onMouseDown={(e) => {
              e.preventDefault();
              e.stopPropagation();
              toggleFile();
            }}
            className={`flex items-center gap-1.5 px-3 py-1.5 rounded-md text-xs font-medium transition-colors select-none touch-manipulation ${
              filePanelOpen ? "bg-white text-brand-600 shadow-sm border border-slate-200/60" : "text-ink-muted hover:text-ink hover:bg-white/60"
            }`}
          >
            <FolderOpen size={14} aria-hidden />
            文件
          </button>
          <button
            type="button"
            title="对话 / 智能指令"
            aria-pressed={chatPanelOpen}
            onMouseDown={(e) => {
              e.preventDefault();
              e.stopPropagation();
              toggleChat();
            }}
            className={`flex items-center gap-1.5 px-3 py-1.5 rounded-md text-xs font-medium transition-colors select-none touch-manipulation ${
              chatPanelOpen ? "bg-white text-brand-600 shadow-sm border border-slate-200/60" : "text-ink-muted hover:text-ink hover:bg-white/60"
            }`}
          >
            <MessageSquare size={14} aria-hidden />
            对话
          </button>
          <button
            type="button"
            title="操作日志 / 数据预览"
            aria-pressed={logPanelOpen}
            onMouseDown={(e) => {
              e.preventDefault();
              e.stopPropagation();
              toggleLog();
            }}
            className={`flex items-center gap-1.5 px-3 py-1.5 rounded-md text-xs font-medium transition-colors select-none touch-manipulation ${
              logPanelOpen ? "bg-white text-brand-600 shadow-sm border border-slate-200/60" : "text-ink-muted hover:text-ink hover:bg-white/60"
            }`}
          >
            <LayoutList size={14} aria-hidden />
            日志·预览
          </button>
        </div>

        <nav className="flex items-center gap-1">
          <button type="button" onClick={() => setShowSettings(true)} className="btn-ghost flex items-center gap-1.5 text-xs">
            <Settings size={14} /> 设置
          </button>
          <button type="button" onClick={() => setShowAudit(true)} className="btn-ghost flex items-center gap-1.5 text-xs">
            <ClipboardList size={14} /> 审计日志
          </button>
          <button type="button" onClick={() => setShowTemplates(true)} className="btn-ghost flex items-center gap-1.5 text-xs">
            <LayoutTemplate size={14} /> 模板
          </button>
        </nav>
      </header>

      <div className="flex-1 min-h-0 flex w-full">
        <PanelGroup direction="horizontal" autoSaveId="excel-agent-layout" className="flex-1">
          <Panel
            id="file-panel"
            ref={filePanelRef}
            defaultSize={20}
            minSize={12}
            maxSize={40}
            collapsible
            onCollapse={() => setFilePanelOpen(false)}
            onExpand={() => setFilePanelOpen(true)}
            className="min-w-0 flex flex-col"
          >
            <div className="h-full overflow-hidden p-2">
              <FilePanel
                currentFile={props.currentFile}
                setCurrentFile={props.setCurrentFile}
                setPreview={props.setPreview}
                onFileChange={() => props.setMessages([])}
              />
            </div>
          </Panel>

          <ResizeHandle />

          <Panel
            id="chat-panel"
            ref={chatPanelRef}
            defaultSize={50}
            minSize={25}
            maxSize={75}
            collapsible
            onCollapse={() => setChatPanelOpen(false)}
            onExpand={() => setChatPanelOpen(true)}
            className="min-w-0 flex flex-col"
          >
            <div className="h-full overflow-hidden p-2">
              <ChatPanel
                settings={props.settings}
                currentFile={props.currentFile}
                messages={props.messages}
                addMessage={props.addMessage}
                isProcessing={props.isProcessing}
                setIsProcessing={props.setIsProcessing}
                setPreview={props.setPreview}
                onSteps={(steps) => setOpLog((prev) => [...prev, ...steps])}
              />
            </div>
          </Panel>

          <ResizeHandle />

          <Panel
            id="log-panel"
            ref={logPanelRef}
            defaultSize={30}
            minSize={15}
            maxSize={50}
            collapsible
            onCollapse={() => setLogPanelOpen(false)}
            onExpand={() => setLogPanelOpen(true)}
            className="min-w-0 flex flex-col"
          >
            <div className="h-full overflow-hidden p-2">
              <LogPanel
                steps={opLog}
                preview={props.preview}
                currentFile={props.currentFile}
                setPreview={props.setPreview}
              />
            </div>
          </Panel>
        </PanelGroup>
      </div>

      {showSettings && (
        <SettingsDialog
          settings={props.settings}
          setSettings={props.setSettings}
          onClose={() => setShowSettings(false)}
        />
      )}
      {showAudit && <AuditViewer onClose={() => setShowAudit(false)} />}
      {showTemplates && (
        <TemplateManager
          currentFile={props.currentFile}
          addMessage={props.addMessage}
          onClose={() => setShowTemplates(false)}
        />
      )}
    </div>
  );
}
