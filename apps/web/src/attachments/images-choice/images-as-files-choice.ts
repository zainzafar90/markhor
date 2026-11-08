import { useSyncExternalStore } from "react";

const PREFIX = "markhor.images-as-files:";
const memory = new Map<string, boolean>();
const listeners = new Set<() => void>();

export type ChoiceSave = { kind: "saved" } | { kind: "failed"; error: unknown };

export function readImagesAsFiles(chat: string): boolean {
  try {
    return localStorage.getItem(PREFIX + chat) === "1";
  } catch {
    return memory.get(chat) ?? false;
  }
}

/* memory keeps the choice when storage refuses */
export function saveImagesAsFiles(chat: string, on: boolean): ChoiceSave {
  memory.set(chat, on);
  listeners.forEach((listener) => listener());

  try {
    if (on) {
      localStorage.setItem(PREFIX + chat, "1");
    } else {
      localStorage.removeItem(PREFIX + chat);
    }

    return { kind: "saved" };
  } catch (error) {
    return { kind: "failed", error };
  }
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function useImagesAsFiles(chat: string): [boolean, (next: boolean) => void] {
  const on = useSyncExternalStore(subscribe, () => readImagesAsFiles(chat));

  return [
    on,
    (next) => {
      const saved = saveImagesAsFiles(chat, next);

      if (saved.kind === "failed") {
        console.warn("markhor: images choice not saved", saved.error);
      }
    },
  ];
}
