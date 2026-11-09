import { useState, type KeyboardEvent } from "react";

import { actionById, type ActionId } from "./shortcut-actions.ts";
import { serializeCombo } from "./shortcut-combo.ts";
import { readRecordedKey } from "./shortcut-record.ts";
import type { SaveResult } from "./shortcut-store.ts";
import {
  currentShortcutEnv,
  resetShortcut,
  saveShortcut,
  swapShortcut,
} from "./use-shortcut-bindings.ts";

export type Message = { kind: "error" | "warn"; text: string };

type Conflict = { by: ActionId; text: string };

type ShortcutRecording = {
  recording: boolean;
  message: Message | null;
  conflict: Conflict | null;
  /* label of the action a swap would move */
  conflictLabel: string | null;
  start(): void;
  cancel(): void;
  reset(): Promise<void>;
  swap(): Promise<void>;
  onKeyDown(event: KeyboardEvent<HTMLButtonElement>): void;
};

function messageOf(result: SaveResult): Message | null {
  if (!result.ok) {
    return { kind: "error", text: result.reason };
  }

  return result.warning ? { kind: "warn", text: result.warning } : null;
}

/* Esc cancels, Backspace clears, Tab moves on */
export function useShortcutRecording(id: ActionId): ShortcutRecording {
  const [recording, setRecording] = useState(false);
  const [message, setMessage] = useState<Message | null>(null);
  const [conflict, setConflict] = useState<Conflict | null>(null);

  function settle(result: SaveResult, text: string | null): void {
    setMessage(messageOf(result));
    setConflict(
      !result.ok && result.by !== undefined && text !== null ? { by: result.by, text } : null,
    );
    setRecording(!result.ok && recording);
  }

  return {
    recording,
    message,
    conflict,
    conflictLabel: conflict ? (actionById(conflict.by)?.label ?? null) : null,
    start() {
      setMessage(null);
      setConflict(null);
      setRecording(true);
    },
    cancel: () => setRecording(false),
    async reset() {
      settle(await resetShortcut(id), null);
      setRecording(false);
    },
    async swap() {
      if (conflict) {
        settle(await swapShortcut(id, conflict.text), null);
      }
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
        setMessage(null);
        setConflict(null);
        setRecording(false);
      } else if (key.kind === "clear") {
        void saveShortcut(id, null).then((result) => settle(result, null));
      } else if (key.kind === "combo") {
        const text = serializeCombo(key.combo, currentShortcutEnv().platform);

        void saveShortcut(id, text).then((result) => settle(result, text));
      }
    },
  };
}
