import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { changePlayer, type PlayerAction, playerMatches, searchTerms, updateDraft, type PlayerDraft } from "./players";
import { usePanelDrag } from "./usePanelDrag";
import { listen } from "@tauri-apps/api/event";
import { Icon, Pin } from "./Icon";
import ShortcutBar from "./App";
import "./quick.css";

const actions: PlayerAction[] = ["Rename", "Clear Note", "Delete Player"];

export function QuickPanel() {
  const input = useRef<HTMLInputElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const cards = useRef<HTMLDivElement>(null);
  const [players, setPlayers] = useState<PlayerDraft[]>([]);
  const [query, setQuery] = useState("");
  const [recent, setRecent] = useState(false);
  const [index, setIndex] = useState(0);
  const [pins, setPins] = useState<string[]>([]);
  const [editing, setEditing] = useState<{ name: string; isNew: boolean } | null>(null);
  const [error, setError] = useState("");
  const [menu, setMenu] = useState("");
  const [action, setAction] = useState<PlayerAction | null>(null);
  const [replacement, setReplacement] = useState("");
  const [baseline, setBaseline] = useState<PlayerDraft[]>([]);
  const [copied, setCopied] = useState(false);
  const [settings, setSettings] = useState("");
  usePanelDrag(panel, setError);

  useEffect(() => {
    const subscription = listen<string>("tray-panel", ({ payload }) => {
      setSettings(payload === "shortcut" || payload === "letters" ? payload : "");
      if (payload === "search") {
        setMenu("");
        setAction(null);
        setReplacement("");
        setError("");
        setEditing(null);
        setBaseline([]);
        setQuery("");
        setRecent(false);
        setIndex(0);
        requestAnimationFrame(() => input.current?.focus());
      }
    });
    return () => { void subscription.then(stop => stop()); };
  }, []);
  const name = query.trim();
  const terms = searchTerms(name);
  const draft = players.find(p => p.name === editing?.name);
  const confirmed = draft !== undefined && draft.text === draft.confirmed;
  const matches = playerMatches(players, name);
  const canCreate = terms.length === 1 && !/[,，、]/.test(name) && matches[0]?.name.toLowerCase() !== name.toLowerCase();
  const count = matches.length || Number(canCreate);
  const expanded = !menu && !draft && (!!name || recent);
  const selected = expanded ? matches[index] : undefined;
  const live = selected && !pins.includes(selected.name) ? selected : undefined;
  const pinned = pins.flatMap(key => players.filter(p => p.name === key));
  const visible = live ? [live, ...pinned] : pinned;

  useEffect(() => {
    const escape = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.isComposing || event.repeat) return;
      if (panel.current?.querySelector("dialog[open]")) return;
      event.preventDefault();
      if (settings) setSettings("");
      else if (menu) closeMenu();
      else hide();
    };
    window.addEventListener("keydown", escape, true);
    if (settings) {
      panel.current?.querySelector<HTMLButtonElement>(".shortcuts:not([hidden]) .binding button")?.focus();
    } else if (menu) {
      const field = panel.current?.querySelector<HTMLInputElement>(".action input");
      if (field) field.select();
      else panel.current?.querySelector<HTMLButtonElement>(".action button")?.focus();
    } else {
      (panel.current?.querySelector("textarea") || input.current)?.focus();
    }
    return () => window.removeEventListener("keydown", escape, true);
  }, [menu, action, settings]);

  useEffect(() => {
    const focus = () => (panel.current?.querySelector<HTMLElement>(".shortcut-bar:not([hidden]) .shortcuts:not([hidden]) .binding button, .action input, .action button, textarea") || input.current)?.focus();
    focus();
    window.addEventListener("focus", focus);
    const observer = new ResizeObserver(([entry]) => {
      void invoke("resize_quick", { height: Math.ceil(entry.contentRect.height) })
        .catch(() => setError("Resize failed"));
    });
    if (panel.current) observer.observe(panel.current);
    return () => {
      observer.disconnect();
      window.removeEventListener("focus", focus);
    };
  }, []);

  useEffect(() => {
    const area = panel.current?.querySelector("textarea");
    if (area) {
      area.focus();
      area.setSelectionRange(area.value.length, area.value.length);
    }
  }, [editing]);

  // Scroll the list only, never the entire transparent WebView.
  useEffect(() => {
    const box = list.current;
    if (!box) return;
    const row = box.children[index] as HTMLElement | undefined;
    if (!row) return;
    const top = row.offsetTop;
    if (top < box.scrollTop) box.scrollTop = top;
    else if (top + row.offsetHeight > box.scrollTop + box.clientHeight) {
      box.scrollTop = top + row.offsetHeight - box.clientHeight;
    }
  }, [index, query, expanded]);

  useEffect(() => {
    const box = cards.current;
    if (!box) return;
    const target = selected && pins.includes(selected.name) ? pins.indexOf(selected.name) : 0;
    const card = box.children[target] as HTMLElement | undefined;
    if (card) box.scrollTop = card.offsetTop;
  }, [selected?.name, pins]);

  function hide() {
    void invoke("hide_quick").catch(() => setError("Hide failed"));
  }

  function closeMenu() {
    setMenu("");
    setReplacement("");
    setAction(null);
    setError("");
    input.current?.focus();
  }

  function applyAction() {
    if (!action) return;
    try {
      const next = changePlayer(players, pins, menu, action, replacement);
      setPlayers(next.players);
      setPins(next.pins);
      if (action === "Rename") search(replacement.trim());
      if (action === "Delete Player") search("");
      closeMenu();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "Update failed");
    }
  }

  async function copySession() {
    try {
      await navigator.clipboard.writeText(JSON.stringify(players, null, 2));
      setError("");
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1400);
    } catch {
      setError("Clipboard unavailable");
    }
  }

  function search(value: string) {
    if (menu) closeMenu();
    setError("");
    setBaseline([]);
    setQuery(value);
    setEditing(null);
    setRecent(false);
    setIndex(0);
    if (list.current) list.current.scrollTop = 0;
  }

  function pin(player: PlayerDraft) {
    setPins(prev => prev.includes(player.name) ? prev.filter(n => n !== player.name) : [player.name, ...prev]);
    input.current?.focus();
    input.current?.select();
  }

  function edit(player?: PlayerDraft) {
    const target = player ?? (canCreate ? { name, text: "" } : null);
    if (!target) return;
    setBaseline(players);
    setPlayers(updateDraft(players, target));
    setEditing({ name: target.name, isNew: !player });
    setQuery(target.name);
    setIndex(0);
  }

  function confirm() {
    if (!draft || confirmed || !draft.text.trim()) return;
    const saved = updateDraft(players, { ...draft, confirmed: draft.text, updatedAt: Date.now() });
    setPlayers(saved);
    setBaseline(saved);
    panel.current?.querySelector("textarea")?.focus();
  }

  return (
    <div className="quick-panel" ref={panel} lang="en">
      <section className="shell">
        <ShortcutBar mode={settings} onBack={() => setSettings("")} />
        <div hidden={!!settings}>
          <div className="search">
            <span className="grip" title="Drag or hold anywhere to move" aria-hidden="true">⠿</span>
            <svg aria-hidden width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.45" strokeLinecap="round">
              <circle cx="10" cy="10" r="7.5" /><path d="M16 16l6 6" />
            </svg>
            <input ref={input} aria-label="Player name" placeholder="Search players…" autoComplete="off" spellCheck={false}
              value={query} maxLength={80} onChange={e => search(e.target.value)}
              onFocus={e => { if (draft) e.target.select(); }}
              role="combobox" aria-expanded={expanded} aria-controls={expanded ? "matches" : undefined}
              aria-activedescendant={expanded && count ? "player-" + index : undefined}
              onKeyDown={event => {
                if (event.nativeEvent.isComposing || menu) return;
                if (event.key === "Enter" || event.key === "F2") {
                  event.preventDefault();
                  if (event.repeat) return;
                  if (selected && event.key === "Enter") pin(selected);
                  else if (expanded) edit(selected);
                  else if (draft) panel.current?.querySelector("textarea")?.focus();
                  else setRecent(true);
                }
                if (event.key === "ArrowDown" || event.key === "ArrowUp") {
                  event.preventDefault();
                  setEditing(null);
                  setRecent(true);
                  const step = event.key === "ArrowDown" ? 1 : -1;
                  setIndex(expanded && count ? (index + step + count) % count : 0);
                }
              }} />
            {!menu && !draft && pins.length > 1 && <button aria-label="Unpin all" title="Unpin all" onClick={() => setPins([])}><Icon name="Unpin" /></button>}
            {query && <button title="Clear search" aria-label="Clear search" onClick={() => {
              search(""); input.current?.focus();
            }}><Icon name="Close" /></button>}
            <button className="dismiss" title="Hide (Esc)" aria-label="Hide" onClick={hide}><Icon name="Hide" /></button>
          </div>
          {error && <div role="alert">{error}</div>}
          {menu && <form className="action" onSubmit={e => { e.preventDefault(); applyAction(); }}>
            <div className="line">
              <strong>{menu}</strong>
              {!action && <div className="choices" role="group" aria-label="Player actions">
                {actions.map(item => <button type="button" key={item} title={item} aria-label={item}
                  className={item === "Delete Player" ? "danger" : ""}
                  onClick={() => setAction(item)}><Icon name={item} /></button>)}
              </div>}
              <button type="button" title="Cancel" aria-label="Cancel" onClick={closeMenu}><Icon name="Close" /></button>
            </div>
            {action && <footer>
              {action === "Rename" ? <input aria-label="New name" value={replacement} maxLength={80}
                onChange={e => { setReplacement(e.target.value); setError(""); }} /> :
                <span>{action === "Delete Player" ? "Delete this player and their note?" : "Clear this note and keep the player?"}</span>}
              <button type="submit" aria-label={action} title={"Confirm " + action} className={action === "Rename" ? "primary" : "danger"}><Icon name={action === "Rename" ? "Save" : action} /></button>
            </footer>}
          </form>}
          {expanded && <>
            <div ref={list} role="listbox" id="matches" aria-label="Players">
              {matches.map((player, i) => {
                const key = player.name.toLowerCase();
                const term = terms.find(t => key.includes(t)) || "";
                const start = key.indexOf(term);
                const end = start + term.length;
                const fixed = pins.includes(player.name);
                const label = fixed ? "Unpin" : "Pin";
                return <button key={player.name} id={"player-" + i} role="option" aria-selected={index === i}
                  aria-label={label + " " + player.name} title={label + " (Enter)"}
                  onPointerMove={() => setIndex(i)} onClick={() => pin(player)}>
                  <b>{player.name.slice(0, start)}<mark>{player.name.slice(start, end)}</mark>{player.name.slice(end)}</b>
                  <span>{player.text.split("\n", 1)[0]}</span>
                  <Pin active={fixed} />
                </button>;
              })}
              {canCreate && !matches.length && <button role="option" id="player-0" aria-selected="true" title="Add player (Enter)" aria-label={"Add " + name} onClick={() => edit()}>
                <Icon name="Add" /><b>{name}</b>
              </button>}
            </div>
            {(!count || players.length > 0) && <footer>
              {!count && "No matches"}
              {canCreate && matches.length > 0 && <button title="Add player" aria-label="Add player" onClick={() => edit()}><Icon name="Add" /></button>}
              {players.length > 0 && <button className="copy" aria-label="Copy JSON"
                title="Copy JSON · All players, including drafts" onClick={copySession}>
                <Icon name={copied ? "Save" : "Copy"} />
              </button>}
            </footer>}
          </>}
          {draft && <div className="editor">
            <div className="line">
              <button title="Back to search" aria-label="Back to search" onClick={() => {
                if (editing?.isNew) setPins(prev => [draft.name, ...prev]);
                search(""); input.current?.focus();
              }}><Icon name="Back" /></button>
              <strong>{draft.name}</strong>
              <button title="Cancel" aria-label="Cancel" onClick={() => {
                setPlayers(baseline); search(""); input.current?.focus();
              }}><Icon name="Close" /></button>
              <button className="primary" title="Save for this session" aria-label="Save"
                disabled={confirmed || !draft.text.trim()} onClick={confirm}><Icon name="Save" /></button>
            </div>
            <textarea aria-label="Note" placeholder="Write a note…" value={draft.text}
              onChange={e => setPlayers(updateDraft(players, { ...draft, text: e.target.value }))} />
          </div>}
          {!menu && !draft && visible.length > 0 && <section className="compare">
            <div className="cards" ref={cards}>
              {visible.map(player => {
                const label = player === live ? "Pin" : "Unpin";
                return <article key={player.name} aria-label={player.name}>
                  <div className="line"><strong>{player.name}</strong>
                    <button title={label} aria-label={label} onClick={() => pin(player)}>
                      <Pin active={player !== live} />
                    </button>
                    <button title="Edit (F2)" aria-label="Edit" onClick={() => edit(player)}><Icon name="Edit" /></button>
                    <button title="More actions" aria-label="More actions" onClick={() => {
                      setMenu(player.name); setReplacement(player.name);
                    }}><Icon name="More" /></button>
                  </div>
                  <p>{player.text || "No note"}</p>
                </article>;
              })}
            </div>
          </section>}
        </div>
      </section>
    </div>
  );
}
