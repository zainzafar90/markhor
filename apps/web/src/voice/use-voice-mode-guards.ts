import { useEffect } from "react";

import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import { isEndKey, voiceShortcutAction } from "./voice-mode-keys.ts";
import type { VoiceController } from "./voice-mode-types.ts";

/* a shell program owns Escape there */
const TERMINAL = ".terminal-surface";

function insideTerminal(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest(TERMINAL) !== null;
}

/* the voice shortcut works anywhere; it is read from the registry */
export function useVoiceShortcut(voice: VoiceController): void {
  const { bindings } = useShortcutBindings();
  const combo = bindings.get("voice.mode") ?? null;

  useEffect(() => {
    if (combo === null) {
      return;
    }

    const onKeyDown = (event: KeyboardEvent): void => {
      const action = voiceShortcutAction(event, combo);

      if (action === "none") {
        return;
      }

      /* nothing else may see this key, so it can never also send */
      event.preventDefault();
      event.stopPropagation();

      if (action === "press") {
        voice.press();
      }
    };

    window.addEventListener("keydown", onKeyDown, true);

    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [voice, combo]);
}

/* while voice mode is on: Esc, a hidden page and a tap during speech */
export function useVoiceGuards(voice: VoiceController, active: boolean): void {
  useEffect(() => {
    if (!active) {
      return;
    }

    const onKeyDown = (event: KeyboardEvent): void => {
      if (isEndKey(event, insideTerminal(event.target))) {
        event.preventDefault();
        event.stopPropagation();
        voice.end("user");
      }
    };
    const onHide = (): void => {
      if (document.visibilityState === "hidden") {
        voice.end("hidden");
      }
    };
    const onPageHide = (): void => voice.end("hidden");
    const onTap = (): void => voice.interrupt();

    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("pointerdown", onTap, true);
    window.addEventListener("pagehide", onPageHide);
    document.addEventListener("visibilitychange", onHide);

    return () => {
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("pointerdown", onTap, true);
      window.removeEventListener("pagehide", onPageHide);
      document.removeEventListener("visibilitychange", onHide);
    };
  }, [voice, active]);
}
