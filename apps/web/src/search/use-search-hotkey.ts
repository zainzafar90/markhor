import { useEffect } from "react";

/* ⌘K on Mac, Ctrl+K elsewhere */
export function useSearchHotkey(onTrigger: () => void): void {
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if ((event.metaKey || event.ctrlKey) && !event.altKey && event.key.toLowerCase() === "k") {
        event.preventDefault();
        onTrigger();
      }
    };

    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, [onTrigger]);
}
