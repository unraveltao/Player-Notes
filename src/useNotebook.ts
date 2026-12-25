import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Player } from "./players";

type Content = { players: Player[]; pins: string[] };
type Notebook = Content & { version: number; revision: number };

export function useNotebook(busy: boolean) {
  const [players, setPlayers] = useState<Player[]>([]);
  const [pins, setPins] = useState<string[]>([]);
  const [ready, setReady] = useState(false);
  const [problem, setProblem] = useState("");
  const accepted = useRef<Notebook | null>(null);
  const latest = useRef<Content | null>(null);
  const saving = useRef<Promise<boolean> | null>(null);
  const blocked = useRef(false);
  const timer = useRef<number | undefined>(undefined);

  function apply(book: Notebook) {
    accepted.current = latest.current = book;
    setPlayers(book.players);
    setPins(book.pins);
    setProblem("");
    setReady(true);
  }

  function dirty() {
    return latest.current?.players !== accepted.current?.players ||
      latest.current?.pins !== accepted.current?.pins;
  }

  // Drain intermediate edits in order, using the last acknowledged revision.
  function flush(): Promise<boolean> {
    window.clearTimeout(timer.current);
    if (saving.current) return saving.current;
    if (!dirty()) return Promise.resolve(true);
    async function drain() {
      try {
        while (dirty() && latest.current && accepted.current) {
          const book: Notebook = { ...accepted.current, ...latest.current };
          book.revision = await invoke<number>("save_notebook", { book });
          accepted.current = book;
        }
        setProblem("");
        return true;
      } catch (error) {
        setProblem(String(error).includes("CONFLICT") ? "Library changed. Local edits pending." : "Save failed. Check storage.");
        return false;
      }
    }
    saving.current = drain().finally(() => { saving.current = null; });
    return saving.current;
  }

  useLayoutEffect(() => {
    blocked.current = busy;
    if (!ready) return;
    latest.current = { players, pins };
    if (dirty()) {
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(flush, busy ? 300 : 0);
    }
  }, [players, pins, busy, ready]);

  useEffect(() => {
    let stopped = false;
    let reading = false;
    function idle() {
      return !stopped && !dirty() && !saving.current && !blocked.current;
    }
    async function refresh() {
      if (reading || !idle()) return;
      reading = true;
      const base = accepted.current;
      try {
        if (base && await invoke<number>("notebook_revision") === base.revision) {
          if (idle()) setProblem("");
          return;
        }
        const next = await invoke<Notebook>("load_notebook");
        if (idle() && base === accepted.current) apply(next);
      } catch {
        if (idle()) setProblem("Cannot read library. Check storage.");
      } finally { reading = false; }
    }
    void refresh();
    const poll = window.setInterval(refresh, 1500);
    const blur = () => { void flush(); };
    window.addEventListener("focus", refresh);
    window.addEventListener("blur", blur);
    const quit = listen("flush-quit", async () => {
      if (!stopped) await invoke("finish_quit", { saved: await flush() });
    });
    return () => {
      stopped = true;
      window.clearInterval(poll);
      window.removeEventListener("focus", refresh);
      window.removeEventListener("blur", blur);
      void quit.then(stop => stop());
    };
  }, []);

  async function recover() {
    if (saving.current) return;
    const local = latest.current;
    try {
      if (dirty()) await navigator.clipboard.writeText(JSON.stringify({ ...accepted.current, ...local }));
      const next = await invoke<Notebook>("load_notebook");
      if (local !== latest.current || saving.current) return;
      apply(next);
      return true;
    } catch { setProblem("Recovery failed. Local edits kept."); }
  }

  return { players, setPlayers, pins, setPins, ready, problem, flush, recover,
    snapshot: () => ({ ...accepted.current, players, pins }) };
}
