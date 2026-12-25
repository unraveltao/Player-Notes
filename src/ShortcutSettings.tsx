import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { modifierKey, readStroke, supportedPreference } from "./shortcut";
import { Icon } from "./Icon";

const preference = "quick-shortcut";

function savedBinding() {
  try {
    return supportedPreference(localStorage.getItem(preference));
  } catch {
    return supportedPreference(null);
  }
}

export function ShortcutSettings({ visible }: { visible: boolean }) {
  const tap = useRef({ key: "", start: 0, end: 0 });
  const receivedKey = useRef("");
  const [initial] = useState(savedBinding);
  const [active, setActive] = useState("");
  const [message, setMessage] = useState("");
  const [recording, setRecording] = useState(false);
  const [busy, setBusy] = useState(true);

  async function register(binding: string, save: boolean) {
    setBusy(true);
    setMessage("");
    try {
      await invoke("bind_shortcut", { binding });
      setActive(binding);
      if (save) {
        try {
          localStorage.setItem(preference, binding);
          setMessage("Shortcut updated");
        } catch {
          setMessage("Active for this session only.");
        }
      }
    } catch (cause) {
      setMessage(String(cause));
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => { void register(initial, false); }, [initial]);

  function listen(enabled: boolean) {
    tap.current = { key: "", start: 0, end: 0 };
    receivedKey.current = "";
    setRecording(enabled);
    setMessage(enabled ? "Press keys or double-tap Ctrl, Alt or Shift." : "");
    void invoke("set_recording", { enabled }).catch(() => {
      setRecording(false);
      setMessage("Recording failed. Restart the app.");
    });
  }

  useEffect(() => {
    if (!visible && recording) listen(false);
  }, [visible, recording]);

  function capture(event: React.KeyboardEvent<HTMLButtonElement>) {
    if (!recording || event.key === "Tab") return;
    event.preventDefault();
    if (event.repeat) return;
    if (event.key === "Escape") return listen(false);
    receivedKey.current = event.code;
    try {
      const key = modifierKey(event.code);
      if (key) {
        const previous = tap.current;
        tap.current = {
          key,
          start: event.timeStamp,
          end: previous.key === key && event.timeStamp - previous.end <= 350 ? previous.end : 0,
        };
        return;
      }
      tap.current.key = "";
      const binding = readStroke(event);
      if (!binding) return;
      listen(false);
      void register(binding, true);
    } catch (error) {
      setMessage(String(error instanceof Error ? error.message : error));
    }
  }

  return (
    <section hidden={!visible} className="shortcuts" lang="en">
      <div className="binding">
        <Icon name="Keyboard" />
        <button type="button" title={recording ? "Cancel recording" : "Change shortcut"} aria-pressed={recording} disabled={busy}
          aria-label={recording ? "Cancel recording" : "Record shortcut " + active}
          onClick={() => listen(!recording)}
          onBlur={() => {
            if (recording) {
              listen(false);
              setMessage("Lost focus. Try another shortcut.");
            }
          }}
          onKeyDown={capture}
          onKeyUp={event => {
            const key = modifierKey(event.code);
            if (recording && key) {
              event.preventDefault();
              const last = tap.current;
              if (key !== last.key || event.timeStamp - last.start > 230 || event.altKey || event.ctrlKey || event.shiftKey) {
                last.key = "";
              } else if (last.end) {
                listen(false);
                void register(key + "+" + key, true);
              } else {
                last.end = event.timeStamp;
                setMessage("Press " + key + " again or Esc to cancel.");
              }
              return;
            }
            if (recording && event.code !== receivedKey.current && /^(Key|Digit|F\d)/.test(event.code) && (event.ctrlKey || event.altKey)) {
              setMessage("Shortcut unavailable. Retry or press Esc.");
            }
          }}>
          {recording ? "Listening…" : active
            ? /^(Ctrl|Alt|Shift)\+\1$/.test(active)
              ? <kbd>Double-tap {active.split("+")[0]}</kbd>
              : active.split("+").map(part => <kbd key={part}>{part}</kbd>)
            : busy ? "…" : <Icon name="Edit" />}
        </button>
      </div>
      {message && <p role="status">{message}</p>}
    </section>
  );
}
