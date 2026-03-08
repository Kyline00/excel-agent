import { useState, useCallback, useEffect } from "react";
import { MainLayout } from "./components/MainLayout";
import { getAppSettings } from "./lib/invoke";
import type { AppSettings, ChatMessage, SheetPreview } from "./types";

const defaultSettings: AppSettings = {
  apiKey: "",
  model: "qwen-max",
  language: "zh",
};

export default function App() {
  const [settings, setSettings] = useState<AppSettings>(defaultSettings);
  const [currentFile, setCurrentFile] = useState<string | null>(null);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [preview, setPreview] = useState<SheetPreview | null>(null);
  const [isProcessing, setIsProcessing] = useState(false);

  useEffect(() => {
    getAppSettings()
      .then((s) => setSettings({ apiKey: s.apiKey || "", model: s.model || "qwen-max", language: s.language || "zh" }))
      .catch(() => {});
  }, []);

  const addMessage = useCallback((msg: Omit<ChatMessage, "id" | "timestamp">) => {
    setMessages((prev) => [...prev, { ...msg, id: crypto.randomUUID(), timestamp: new Date() }]);
  }, []);

  return (
    <MainLayout
      settings={settings}
      setSettings={setSettings}
      currentFile={currentFile}
      setCurrentFile={setCurrentFile}
      messages={messages}
      setMessages={setMessages}
      addMessage={addMessage}
      preview={preview}
      setPreview={setPreview}
      isProcessing={isProcessing}
      setIsProcessing={setIsProcessing}
    />
  );
}
