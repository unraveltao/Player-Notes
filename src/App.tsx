import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { isHealth } from "./health";
import { ShortcutSettings } from "./ShortcutSettings";
import { LetterSettings } from "./Orb";
import { Icon } from "./Icon";

export default function ShortcutBar({ mode, onBack }: { mode: string; onBack: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [result, setResult] = useState("");

  async function runNativeHealth() {
    setResult("Checking…");
    dialog.current?.showModal();
    try {
      const health = await invoke<unknown>("native_health");
      if (!isHealth(health)) throw new Error("Unexpected native_health payload");
      setResult(JSON.stringify(health));
    } catch (error) {
      setResult(String(error));
    }
  }

  return (
    <div className="shortcut-bar" hidden={!mode}>
      <button title="Back to search" aria-label="Back to search" onClick={onBack}><Icon name="Back" /></button>
      <ShortcutSettings visible={mode === "shortcut"} />
      <LetterSettings visible={mode === "letters"} />
      <button title="Run diagnostics" aria-label="Run diagnostics" onClick={runNativeHealth}><Icon name="Info" /></button>
      <dialog ref={dialog} aria-label="Diagnostics">
        <button title="Close" aria-label="Close" onClick={() => dialog.current?.close()}><Icon name="Close" /></button>
        <pre role="status">{result}</pre>
      </dialog>
    </div>
  );
}
