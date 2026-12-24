import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { modifierKey, readStroke, supportedPreference } from "./shortcut";

const preference = "quick-shortcut";


function savedBinding() {
  try {
    return supportedPreference(localStorage.getItem(preference));
  } catch {
    return supportedPreference(null);
  }
}

export function ShortcutSettings() {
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
          setMessage("已更新快捷键");
        } catch {
          setMessage("快捷键已生效，但无法保存到下次启动。");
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
    setMessage(enabled ? "按组合键或双击 Ctrl、Alt、Shift，Esc 取消" : "已取消录制");
    void invoke("set_recording", { enabled }).catch(() => {
      setRecording(false);
      setMessage("录制状态同步失败，请重新启动。");
    });
  }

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
    <section className="shortcuts" lang="zh-CN">
      <div className="binding">
        <strong>快速唤出</strong>
        <button type="button" aria-pressed={recording} disabled={busy}
          aria-label={recording ? "取消录制" : "录制快捷键 " + active}
          onClick={() => listen(!recording)}
          onBlur={() => {
            if (recording) {
              listen(false);
              setMessage("焦点已移开，录制取消。若快捷键已被占用，请换一个。");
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
                setMessage("再按一次 " + key + "，或按 Esc 取消");
              }
              return;
            }
            if (recording && event.code !== receivedKey.current && /^(Key|Digit|F\d)/.test(event.code) && (event.ctrlKey || event.altKey)) {
              setMessage("未能录入，快捷键可能已被占用。请重试或按 Esc。");
            }
          }}>
          {recording ? "●　正在监听…" : active
            ? /^(Ctrl|Alt|Shift)\+\1$/.test(active)
              ? <kbd>双击 {active.split("+")[0]}</kbd>
              : active.split("+").map(part => <kbd key={part}>{part}</kbd>)
            : busy ? "注册中…" : "点击录制"}
        </button>
      </div>
      <p role="status">{message || "点击键帽改绑 · 支持组合键或双击 Ctrl、Alt、Shift"}</p>
    </section>
  );
}
