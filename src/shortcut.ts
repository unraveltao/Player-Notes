type Stroke = Pick<KeyboardEvent, "code" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey">;

export function readStroke(event: Stroke) {
  const { code, ctrlKey, altKey, shiftKey, metaKey } = event;
  if (metaKey) throw new Error("Windows 键由系统使用，请换一个组合。");
  if (/^(Control|Alt|Shift)(Left|Right)$/.test(code)) return null;
  const parts = [ctrlKey && "Ctrl", altKey && "Alt", shiftKey && "Shift"].filter(Boolean);
  const letter = /^Key[A-Z]$/.test(code);
  const fn = /^F([1-9]|1[0-9]|2[0-4])$/.test(code);
  if (code === "F12") throw new Error("F12 是系统保留键，请换一个。");
  const extra = /^(Digit[0-9]|Numpad[0-9]|Space|Backquote|Insert|Home|End|PageUp|PageDown)$/.test(code);
  if (!fn && (!parts.length || (!letter && !extra) || (shiftKey && !ctrlKey && !altKey))) {
    throw new Error("请使用组合键，或双击 Ctrl、Alt、Shift。");
  }
  const key = code.replace(/^(Key|Digit)/, "");
  if (parts.length === 1 && ctrlKey && /^(A|C|F|H|L|N|O|P|R|S|T|V|W|X|Y|Z|Space|Home|End|Insert)$/.test(key)) {
    throw new Error("这是常用快捷键，请换一个组合。");
  }
  return [...parts, key].join("+");
}

export function modifierKey(code: string) {
  if (/^Control(Left|Right)$/.test(code)) return "Ctrl";
  if (/^Alt(Left|Right)$/.test(code)) return "Alt";
  if (/^Shift(Left|Right)$/.test(code)) return "Shift";
  return "";
}

export function supportedPreference(value: string | null) {
  if (value && /^[A-Z][+>][A-Z]$/.test(value)) return "Ctrl+Alt+V";
  return value || "Ctrl+Alt+Shift+P";
}
