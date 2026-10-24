import { useEffect } from "react";

const IS_MAC = /Mac|iPhone|iPad/.test(globalThis.navigator?.userAgent ?? "");

/* browsers may keep ⌘N for a new window */
export function useNewChatHotkey(onTrigger: () => void): void {
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      const command = IS_MAC ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;

      if (command && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "n") {
        event.preventDefault();
        onTrigger();
      }
    };

    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, [onTrigger]);
}
