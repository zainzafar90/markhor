import { useEffect, useRef } from "react";

import type { Bindings } from "../shortcuts/shortcut-actions.ts";
import { isRecordingTarget } from "../shortcuts/shortcut-record.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import {
  cycleRecent,
  readChatShortcut,
  releasesCycle,
  rememberRecent,
  sidebarTarget,
} from "./chat-shortcuts.ts";

type Latest = {
  chats: readonly string[];
  selected: string | null;
  open(id: string): void;
  bindings: Bindings;
};

function endsCycle(key: string, bindings: Bindings): boolean {
  return (
    releasesCycle(key, bindings.get("chat.recent.next") ?? null) ||
    releasesCycle(key, bindings.get("chat.recent.previous") ?? null)
  );
}

/* window capture: works while the composer has focus */
export function useChatShortcuts(
  chats: readonly string[],
  selected: string | null,
  open: (id: string) => void,
): void {
  const { bindings } = useShortcutBindings();
  const latest = useRef<Latest>({ chats, selected, open, bindings });
  const recent = useRef<string[]>([]);
  const cursor = useRef<number | null>(null);

  useEffect(() => {
    latest.current = { chats, selected, open, bindings };

    if (selected !== null && cursor.current === null) {
      recent.current = rememberRecent(recent.current, selected);
    }
  }, [chats, selected, open, bindings]);

  useEffect(() => {
    const endCycle = (): void => {
      const { selected: current } = latest.current;

      cursor.current = null;

      if (current !== null) {
        recent.current = rememberRecent(recent.current, current);
      }
    };

    const onKeyDown = (event: KeyboardEvent): void => {
      const shortcut = readChatShortcut(event, latest.current.bindings);

      if (shortcut === null || isRecordingTarget(event.target)) {
        return;
      }

      event.preventDefault();

      const { chats: list, selected: current, open: go } = latest.current;
      let target: string | null;

      if (shortcut.kind === "recent") {
        cursor.current = cycleRecent(recent.current.length, cursor.current ?? 0, shortcut.step);
        target = recent.current[cursor.current] ?? null;
      } else {
        target = sidebarTarget(shortcut, list, current);
      }

      if (target !== null && target !== current) {
        go(target);
      }
    };

    const onKeyUp = (event: KeyboardEvent): void => {
      if (cursor.current !== null && endsCycle(event.key, latest.current.bindings)) {
        endCycle();
      }
    };

    window.addEventListener("keydown", onKeyDown, { capture: true });
    window.addEventListener("keyup", onKeyUp, { capture: true });
    window.addEventListener("blur", endCycle);

    return () => {
      window.removeEventListener("keydown", onKeyDown, { capture: true });
      window.removeEventListener("keyup", onKeyUp, { capture: true });
      window.removeEventListener("blur", endCycle);
    };
  }, []);
}
