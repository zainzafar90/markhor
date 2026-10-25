import { useEffect } from "react";

export const IS_MAC = /Mac|iPhone|iPad/.test(globalThis.navigator?.userAgent ?? "");

export const PALETTE_KEYS = IS_MAC
  ? { aria: "Meta+K", cap: "⌘K" }
  : { aria: "Control+K", cap: "Ctrl K" };

export function isPaletteKey(
  event: Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">,
  mac: boolean,
): boolean {
  const command = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;

  return command && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "k";
}

/* ⌘K on Mac, Ctrl+K elsewhere */
export function usePaletteHotkey(onTrigger: () => void): void {
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (isPaletteKey(event, IS_MAC)) {
        event.preventDefault();
        onTrigger();
      }
    };

    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, [onTrigger]);
}
