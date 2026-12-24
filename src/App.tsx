import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { isHealth, isTauriRuntime } from "./health";
import { ShortcutSettings } from "./ShortcutSettings";

export default function App() {
  const dialog = useRef<HTMLDialogElement>(null);
  const [result, setResult] = useState("");

  async function runNativeHealth() {
    setResult("正在检测…");
    dialog.current?.showModal();
    try {
      const health = await invoke<unknown>("native_health");
      if (!isHealth(health)) throw new Error("Unexpected native_health payload");
      setResult(JSON.stringify(health));
    } catch (error) {
      setResult(String(error));
    }
  }

  if (!isTauriRuntime(globalThis)) {
    return <main className="app">浏览器预览无法注册全局快捷键或运行原生检测，请使用桌面版。</main>;
  }

  return (
    <main className="app" lang="zh-CN">
      <ShortcutSettings />
      <button className="health" title="运行原生检测" aria-label="运行原生检测" onClick={runNativeHealth}>ⓘ</button>
      <dialog ref={dialog} aria-label="原生检测">
        <button aria-label="关闭" onClick={() => dialog.current?.close()}>×</button>
        <pre role="status">{result}</pre>
      </dialog>
    </main>
  );
}
