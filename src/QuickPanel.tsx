import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { playerMatches, searchTerms, updateDraft, type PlayerDraft } from "./players";
import { usePanelDrag } from "./usePanelDrag";
import "./quick.css";

const stamp = (p: PlayerDraft) => p.text !== p.confirmed ? "草稿" :
  p.updatedAt ? new Date(p.updatedAt).toLocaleTimeString("zh-CN", {hour:"2-digit", minute:"2-digit"}) : "已暂存";

function suit(name: string) {
  return "♠♣♦♥"[Array.from(name).reduce((sum, c) => sum + c.charCodeAt(0), 0) % 4];
}

function Pin({ active }: { active: boolean }) {
  return <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24" stroke="currentColor"
    strokeWidth="1.6" strokeLinejoin="round" fill={active ? "currentColor" : "none"}>
    <path d="M8 3h8l-1 7 4 4v1H5v-1l4-4zM12 15v7" />
  </svg>;
}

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
  const [editing, setEditing] = useState<string | null>(null);
  const [error, setError] = useState("");
  usePanelDrag(panel, setError);
  const name = query.trim();
  const terms = searchTerms(name);
  const draft = players.find(p => p.name === editing);
  const confirmed = draft !== undefined && draft.text === draft.confirmed;
  const matches = playerMatches(players, name);
  const canCreate = terms.length === 1 && !/[,，、]/.test(name) && matches[0]?.name.toLowerCase() !== name.toLowerCase();
  const count = matches.length || Number(canCreate);
  const expanded = !draft && (!!name || recent);
  const selected = expanded ? matches[index] : undefined;
  const live = selected && !pins.includes(selected.name) ? selected : undefined;
  const pinned = pins.flatMap(key => players.filter(p => p.name === key));
  const visible = live ? [live, ...pinned] : pinned;

  useEffect(() => {
    const focus = () => (panel.current?.querySelector("textarea") || input.current)?.focus();
    const escape = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.isComposing || event.repeat) return;
      event.preventDefault();
      hide();
    };
    window.addEventListener("keydown", escape, true);
    focus();
    window.addEventListener("focus", focus);
    const observer = new ResizeObserver(([entry]) => {
      void invoke("resize_quick", { height: Math.ceil(entry.contentRect.height) })
        .catch(() => setError("调整窗口失败"));
    });
    if (panel.current) observer.observe(panel.current);
    return () => {
      window.removeEventListener("keydown", escape, true);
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
    void invoke("hide_quick").catch(() => setError("隐藏失败"));
  }

  function search(value: string) {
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
    setPlayers(updateDraft(players, target));
    setEditing(target.name);
    setQuery(target.name);
    setIndex(0);
  }

  function confirm() {
    if (!draft || confirmed || !draft.text.trim()) return;
    setPlayers(updateDraft(players, { ...draft, confirmed: draft.text, updatedAt: Date.now() }));
    panel.current?.querySelector("textarea")?.focus();
  }

  return (
    <div className="quick-panel" ref={panel} lang="zh-CN">
      <section className="shell">
        <div className="search">
          <span className="grip" title="直接拖动，或长按面板任意位置拖动" aria-hidden="true">⠿</span>
          <svg aria-hidden width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
            <circle cx="10" cy="10" r="7.5" /><path d="M16 16l6 6" />
          </svg>
          <input ref={input} aria-label="玩家名字" placeholder="搜索玩家名字…" autoComplete="off" spellCheck={false}
            value={query} maxLength={80} onChange={e => search(e.target.value)}
            onFocus={e => { if (draft) e.target.select(); }}
            role="combobox" aria-expanded={expanded} aria-controls={expanded ? "matches" : undefined}
            aria-activedescendant={expanded && count ? "player-" + index : undefined}
            onKeyDown={event => {
              if (event.nativeEvent.isComposing) return;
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
          <button className="dismiss" aria-label="隐藏快捷栏" title="隐藏快捷栏 (Esc)" onClick={hide}>{error || "Esc"}</button>
        </div>
        {expanded && <>
          <div className="hint">玩家　{matches.length}<span>匹配度优先 · 同级按最近记录</span></div>
          <div ref={list} role="listbox" id="matches" aria-label="本次运行的玩家">
            {matches.map((player, i) => {
              const key = player.name.toLowerCase();
              const term = terms.find(t => key.includes(t)) || "";
              const start = key.indexOf(term);
              const end = start + term.length;
              const preview = player.text.replace(/^【测试】/, "").split(/[，。；、\n]/)[0];
              const fixed = pins.includes(player.name);
              return <button key={player.name} id={"player-" + i} role="option" aria-selected={index === i}
                aria-label={player.name + (fixed ? " 已固定" : " 固定")}
                onPointerMove={() => setIndex(i)} onClick={() => pin(player)}>
                <small>{i + 1}</small><i>{suit(player.name)}</i>
                <b>{player.name.slice(0, start)}<mark>{player.name.slice(start, end)}</mark>{player.name.slice(end)}</b>
                <span>{preview || "暂无笔记"}</span><time>{stamp(player)}</time>
                <Pin active={fixed} />
              </button>;
            })}
            {canCreate && !matches.length && <button role="option" id="player-0" aria-selected="true" onClick={() => edit()}>
              ＋ 新建草稿「{name}」
            </button>}
          </div>
          <footer>
            <kbd>↑ ↓</kbd> 预览 <kbd>Enter</kbd> {matches.length ? "固定 / 取消" : "新建"} <kbd>F2</kbd> 编辑
            {canCreate && matches.length > 0
              ? <button className="add"
                  onClick={() => edit()}>＋ 新建</button>
              : <span>逗号分隔多人</span>}
          </footer>
        </>}
        {draft && <div className="editor">
          <strong>{draft.name}</strong>
          <textarea aria-label="观察笔记" placeholder="输入观察笔记…" value={draft.text}
            onChange={e => setPlayers(updateDraft(players, { ...draft, text: e.target.value }))} />
          <footer>
            <button onClick={() => { search(""); input.current?.focus(); }}>继续搜人</button>
            <span role="status">{confirmed ? "已暂存 · 可继续补充 · 退出清空" : "仅本次运行 · 退出清空"}</span>
            <button disabled={confirmed || !draft.text.trim()} onClick={confirm}>确认暂存</button>
          </footer>
        </div>}
      </section>
      {!draft && visible.length > 0 && <section className="compare">
        <div className="heading">{live ? "快速预览" : "玩家对照"}
          {pins.length > 0 && <>　·　已固定 {pins.length} 人<button onClick={() => setPins([])}>清空固定</button></>}
          {!pins.length && <span>仅本次运行 · 退出清空</span>}
        </div>
        <div className="cards" ref={cards}>
          {visible.map(player => <article key={player.name} className={player === live ? "live" : ""}>
            <div className="line"><i>{suit(player.name)}</i><strong>{player.name}</strong>
              <button onClick={() => pin(player)}>{player === live ? "＋ 固定" : "取消固定"}</button>
              <button className="edit" onClick={() => edit(player)}>编辑笔记</button>
            </div>
            <small>{stamp(player)}　·　{player.confirmed === player.text ? "本次暂存" : "未确认"}</small>
            <p>{player.text || "暂无笔记"}</p>
          </article>)}
        </div>
      </section>}
    </div>
  );
}
