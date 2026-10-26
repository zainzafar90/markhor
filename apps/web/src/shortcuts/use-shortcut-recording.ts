import { useState, type KeyboardEvent } from "react";

import type { ActionId } from "./shortcut-actions.ts";
import { serializeCombo } from "./shortcut-combo.ts";
import { readRecordedKey } from "./shortcut-record.ts";
import { currentShortcutEnv, resetShortcut, saveShortcut } from "./use-shortcut-bindings.ts";

export type Message = { kind: "error" | "warn"; text: string };

export type ShortcutRecording = {
  recording: boolean;
  message: Message | null;
  start(): void;
  cancel(): void;
  reset(): void;
  onKeyDown(event: KeyboardEvent<HTMLButtonElement>): void;
};

/* one chip's recording: Esc cancels, Backspace clears, Tab moves on */
export function useShortcutRecording(id: ActionId): ShortcutRecording {
  const [recording, setRecording] = useState(false);
  const [message, setMessage] = useState<Message | null>(null);

  function save(text: string | null): void {
    const result = saveShortcut(id, text);

    if (!result.ok) {
      setMessage({ kind: "error", text: result.reason });
      return;
    }

    setMessage(result.warning ? { kind: "warn", text: result.warning } : null);
    setRecording(false);
  }

  return {
    recording,
    message,
    start() {
      setMessage(null);
      setRecording(true);
    },
    cancel: () => setRecording(false),
    reset() {
      const result = resetShortcut(id);

      setMessage(result.ok ? null : { kind: "error", text: result.reason });
      setRecording(false);
    },
    onKeyDown(event) {
      if (!recording || event.nativeEvent.isComposing) {
        return;
      }

      const key = readRecordedKey(event);

      if (key.kind === "passthrough") {
        return;
      }

      event.preventDefault();
      event.stopPropagation();

      if (key.kind === "cancel") {
        setRecording(false);
      } else if (key.kind === "clear") {
        save(null);
      } else if (key.kind === "combo") {
        save(serializeCombo(key.combo, currentShortcutEnv().platform));
      }
    },
  };
}
