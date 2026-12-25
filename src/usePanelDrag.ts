import { useEffect, type RefObject } from "react";
import { invoke } from "@tauri-apps/api/core";

const HOLD_MS = 200;
const SLOP = 5;

export function usePanelDrag(panel: RefObject<HTMLDivElement>, setError: (message: string) => void) {
  useEffect(() => {
    const root = panel.current;
    if (!root) return;
    let timer: number | undefined;
    let x = 0, y = 0;
    let direct = false;
    let dragged = false;

    function cancel() {
      window.clearTimeout(timer);
      timer = undefined;
    }

    function drag() {
      cancel();
      dragged = true;
      void invoke("drag_quick").catch(() => setError("Move failed"));
    }

    function down(e: PointerEvent) {
      cancel();
      dragged = false;
      if (e.pointerType !== "mouse" || e.button !== 0 || !(e.target instanceof Element)) return;
      if (e.target.closest(".search") && !e.target.closest("button, input")) {
        e.preventDefault();
        drag();
        return;
      }
      // Empty search and card headers have nothing to select. Move on first motion.
      direct = e.target.matches("input:placeholder-shown") ||
        (!!e.target.closest(".line, footer") && !e.target.closest("button, input"));
      x = e.clientX;
      y = e.clientY;
      timer = window.setTimeout(drag, HOLD_MS);
    }

    function move(e: PointerEvent) {
      // Moving immediately selects text. A steady hold starts a native window drag.
      if (timer === undefined) return;
      if (!(e.buttons & 1)) return cancel();
      if (Math.hypot(e.clientX - x, e.clientY - y) > SLOP) {
        if (direct) drag();
        else cancel();
      }
    }

    function click(e: MouseEvent) {
      // Native dragging can consume pointerup but leave a click over the original button.
      if (dragged && e.detail > 0) {
        e.preventDefault();
        e.stopPropagation();
      }
    }

    root.addEventListener("pointerdown", down, true);
    root.addEventListener("click", click, true);
    window.addEventListener("pointermove", move, true);
    window.addEventListener("pointerup", cancel, true);
    window.addEventListener("pointercancel", cancel, true);
    window.addEventListener("blur", cancel);
    window.addEventListener("keydown", cancel, true);
    return () => {
      cancel();
      root.removeEventListener("pointerdown", down, true);
      root.removeEventListener("click", click, true);
      window.removeEventListener("pointermove", move, true);
      window.removeEventListener("pointerup", cancel, true);
      window.removeEventListener("pointercancel", cancel, true);
      window.removeEventListener("blur", cancel);
      window.removeEventListener("keydown", cancel, true);
    };
  }, [panel, setError]);
}
