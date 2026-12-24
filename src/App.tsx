import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { isHealth, isTauriRuntime, type Health } from "./health";

const nativeRuntime = isTauriRuntime(globalThis);

export default function App() {
  const [status, setStatus] = useState<"idle" | "running" | "ok" | "error">("idle");
  const [health, setHealth] = useState<Health | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function runNativeHealth() {
    if (!nativeRuntime) return;
    setStatus("running");
    setError(null);
    try {
      const result = await invoke<unknown>("native_health");
      if (!isHealth(result)) throw new Error("Unexpected native_health payload");
      setHealth(result);
      setStatus("ok");
    } catch (cause) {
      setHealth(null);
      setError(cause instanceof Error ? cause.message : String(cause));
      setStatus("error");
    }
  }

  return (
    <main className="app">
      <header>
        <p className="eyebrow">P0 technical spike</p>
        <h1>Player Notes</h1>
        <p>
          Local-first Windows notes and game review shell. No gameplay capture,
          automation, telemetry, or provider calls.
        </p>
      </header>

      {!nativeRuntime && (
        <section className="notice" role="status">
          Browser preview fallback: the native Tauri shell is not attached, so
          the native health command is unavailable and its result is never
          simulated.
        </section>
      )}

      <section className="panel">
        <button onClick={runNativeHealth} disabled={!nativeRuntime || status === "running"}>
          {status === "running" ? "Checking native health..." : "Run native health command"}
        </button>
        {status === "idle" && nativeRuntime && <p>Native shell detected. Run the command to query Rust.</p>}
        {status === "ok" && health && (
          <div role="status">
            <p>Native health response received from the Tauri command.</p>
            <pre>{JSON.stringify(health, null, 2)}</pre>
          </div>
        )}
        {status === "error" && <p role="alert">Native command failed: {error}</p>}
      </section>

      <footer>
        This P0 shell does not write to any production database and exposes no
        approval or write endpoint.
      </footer>
    </main>
  );
}
