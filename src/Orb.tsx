import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Icon } from "./Icon";
import "./orb.css";

type Status = { enabled: boolean; keys: string; paused: boolean };

export function Orb() {
  const [status, setStatus] = useState<Status>();
  const [error, setError] = useState("");
  const start = useRef<{ x: number; y: number } | null>(null);
  const moved = useRef(false);

  useEffect(() => {
    const failures = listen<string>("orb-error", event => setError(event.payload));
    const subscription = listen<Status>("orb-status", event => {
      setStatus(event.payload);
      setError("");
    });
    void subscription.then(() => invoke<Status>("orb_status")).then(setStatus).catch(e => setError(String(e)));
    return () => {
      void subscription.then(stop => stop());
      void failures.then(stop => stop());
    };
  }, []);

  function action(action: string) {
    void invoke("orb_action", { action }).catch(e => setError(String(e)));
  }

  const label = error || (status
    ? [status.keys, status.enabled ? (status.paused ? "Paused" : "Listening") : "Off",
       "Click to toggle", "Right-click to bind"].join(" · ")
    : "Loading…");

  return <button className="orb" title={label} aria-label={label} aria-pressed={!!status?.enabled}
    data-error={!!error} data-paused={status?.paused} onContextMenu={e => { e.preventDefault(); action("settings"); }}
    onPointerDown={e => {
      if (e.button !== 0) return;
      moved.current = false;
      start.current = { x: e.screenX, y: e.screenY };
      e.currentTarget.setPointerCapture(e.pointerId);
    }}
    onPointerMove={e => {
      const origin = start.current;
      if (!origin || !(e.buttons & 1) || Math.hypot(e.screenX - origin.x, e.screenY - origin.y) < 4) return;
      moved.current = true;
      start.current = null;
      e.currentTarget.releasePointerCapture(e.pointerId);
      action("drag");
    }}
    onPointerUp={() => { start.current = null; }}
    onPointerCancel={() => { start.current = null; }}
    onClick={() => {
      if (moved.current || !status) return;
      setError("");
      void invoke<Status>("orb_status", { enabled: !status.enabled }).then(setStatus).catch(e => setError(String(e)));
    }}>
    <svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true" fill="none"
      stroke="currentColor" strokeWidth="1.55" strokeLinecap="round" strokeLinejoin="round">
      <path d="M12 3C10 6 4 9 4 13a4 4 0 0 0 7 2l-2 5h6l-2-5a4 4 0 0 0 7-2c0-4-6-7-8-10Z"/>
    </svg>
  </button>;
}

const preference = "orb-letters";

export function LetterSettings({ visible }: { visible: boolean }) {
  const [keys, setKeys] = useState("V");
  const [pending, setPending] = useState<string[] | null>(null);
  const [message, setMessage] = useState("");
  const field = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    try {
      const saved = localStorage.getItem(preference);
      if (saved) void invoke<Status>("orb_status", { keys: saved }).then(s => setKeys(s.keys)).catch(e => setMessage(String(e)));
    } catch { setMessage("Session only"); }
  }, []);

  useEffect(() => {
    setPending(null);
    if (visible) field.current?.focus();
  }, [visible]);

  async function save(value: string) {
    setPending(null);
    try {
      const result = await invoke<Status>("orb_status", { keys: value });
      setKeys(result.keys);
      setMessage(result.enabled ? "Ready when hidden" : "Click the orb to enable");
      try { localStorage.setItem(preference, value); }
      catch { setMessage("Session only"); }
    } catch (e) { setMessage(String(e)); }
  }

  return <section hidden={!visible} className="shortcuts">
    <div className="binding">
      <Icon name="Keyboard" />
      <button ref={field} title="Change orb letters" aria-label="Change orb letters"
        aria-pressed={pending !== null}
        onClick={() => { setMessage(""); setPending(pending ? null : []); }}
        onBlur={() => setPending(null)}
        onKeyDown={e => {
          if (!pending || e.key === "Tab") return;
          e.preventDefault();
          if (e.repeat) return;
          if (!/^Key[A-Z]$/.test(e.code) || e.ctrlKey || e.shiftKey || e.altKey || e.metaKey) {
            setPending(null);
            setMessage("Letters only");
            return;
          }
          setPending([...pending, e.code.slice(3)]);
        }}
        onKeyUp={e => {
          if (pending?.length && pending.includes(e.code.slice(3))) void save(pending.join("+"));
        }}>
        {pending && !pending.length ? "Listening…" : (pending || keys.split("+")).map(key => <kbd key={key}>{key}</kbd>)}
      </button>
    </div>
    <p role="status">{message || (pending ? "Hold letters together, then release" : "Orb shortcut · Each letter is reserved while listening")}</p>
  </section>;
}
