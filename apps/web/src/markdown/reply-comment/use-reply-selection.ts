import { useEffect, useRef, useState } from "react";

import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { isOnScreen } from "./reply-comment-place.ts";
import { replyOf, replySelection, type ReplySelection } from "./reply-comment-selection.ts";

const SETTLE_MS = 150;

/* a reply is streaming while its run is active and it is the newest block */
export function isStreamingReply(store: TranscriptStore, blockId: string): boolean {
  const block = store.blocks.get(blockId);

  if (block?.kind !== "assistant_text" || block.run_id === null) {
    return false;
  }

  return store.activeRunId() === block.run_id && store.blocks.order().at(-1) === blockId;
}

function same(a: ReplySelection | null, b: ReplySelection | null): boolean {
  if (a === null || b === null) {
    return a === b;
  }

  return (
    a.blockId === b.blockId &&
    a.quote === b.quote &&
    a.box.left === b.box.left &&
    a.box.top === b.box.top &&
    a.box.bottom === b.box.bottom
  );
}

/* the selected span of one finished reply; idle work is one closest() */
export function useReplySelection(
  store: TranscriptStore,
  frozen: boolean,
): { target: ReplySelection | null; clear(): void } {
  const [target, setTarget] = useState<ReplySelection | null>(null);
  const frozenRef = useRef(frozen);
  const shown = useRef(false);

  useEffect(() => {
    frozenRef.current = frozen;
  }, [frozen]);

  useEffect(() => {
    let frame = 0;
    let settle = 0;
    let pressing = false;

    function show(next: ReplySelection | null): void {
      shown.current = next !== null;
      setTarget((prev) => (same(prev, next) ? prev : next));
    }

    function compute(): void {
      frame = 0;

      if (!frozenRef.current) {
        const next = replySelection(document.getSelection(), (id) => isStreamingReply(store, id));
        const view = { width: window.innerWidth, height: window.innerHeight };

        show(next && isOnScreen(next.box, view) ? next : null);
      }
    }

    function schedule(): void {
      if (frame === 0) {
        frame = requestAnimationFrame(compute);
      }
    }

    function onSelectionChange(): void {
      if (frozenRef.current) {
        return;
      }

      if (!replyOf(document.getSelection()?.anchorNode ?? null)) {
        if (shown.current) {
          show(null);
        }

        return;
      }

      if (!pressing) {
        schedule();
      }
    }

    /* a mouse drag shows the button on release; touch has no release */
    function onPointerDown(event: PointerEvent): void {
      pressing = event.pointerType === "mouse";
    }

    function onPointerUp(): void {
      if (pressing) {
        pressing = false;
        schedule();
      }
    }

    /* fixed position goes stale on scroll: hide, then re-place */
    function onMove(): void {
      if (!shown.current || frozenRef.current) {
        return;
      }

      show(null);
      window.clearTimeout(settle);
      settle = window.setTimeout(schedule, SETTLE_MS);
    }

    document.addEventListener("selectionchange", onSelectionChange);
    document.addEventListener("pointerdown", onPointerDown, true);
    document.addEventListener("pointerup", onPointerUp, true);
    document.addEventListener("pointercancel", onPointerUp, true);
    document.addEventListener("scroll", onMove, { capture: true, passive: true });
    window.addEventListener("resize", onMove);

    return () => {
      cancelAnimationFrame(frame);
      window.clearTimeout(settle);
      document.removeEventListener("selectionchange", onSelectionChange);
      document.removeEventListener("pointerdown", onPointerDown, true);
      document.removeEventListener("pointerup", onPointerUp, true);
      document.removeEventListener("pointercancel", onPointerUp, true);
      document.removeEventListener("scroll", onMove, true);
      window.removeEventListener("resize", onMove);
    };
  }, [store]);

  return {
    target,
    clear() {
      shown.current = false;
      setTarget(null);
    },
  };
}
