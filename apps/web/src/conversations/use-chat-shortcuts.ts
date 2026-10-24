import { useEffect, useRef } from "react";

import { cycleRecent, readChatShortcut, rememberRecent, sidebarTarget } from "./chat-shortcuts.ts";

const IS_MAC = /Mac|iPhone|iPad/.test(globalThis.navigator?.userAgent ?? "");

type Latest = { chats: readonly string[]; selected: string | null; open(id: string): void };

/* window capture: works while the composer has focus */
export function useChatShortcuts(
  chats: readonly string[],
  selected: string | null,
  open: (id: string) => void,
): void {
  const latest = useRef<Latest>({ chats, selected, open });
  const recent = useRef<string[]>([]);
  const cursor = useRef<number | null>(null);

  useEffect(() => {
    latest.current = { chats, selected, open };

    if (selected !== null && cursor.current === null) {
      recent.current = rememberRecent(recent.current, selected);
    }
  }, [chats, selected, open]);

  useEffect(() => {
    const endCycle = (): void => {
      const { selected: current } = latest.current;

      cursor.current = null;

      if (current !== null) {
        recent.current = rememberRecent(recent.current, current);
      }
    };

    const onKeyDown = (event: KeyboardEvent): void => {
      const shortcut = readChatShortcut(event, IS_MAC);

      if (shortcut === null) {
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
      if (event.key === "Control" && cursor.current !== null) {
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
