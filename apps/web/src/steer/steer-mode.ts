import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "../markdown/code-run-setting.ts";
import type { SteerMode } from "./steer-gate.ts";

const MODE_KEY = "zenro.steer.mode";

const listeners = new Set<() => void>();

/* unreadable storage means the default, queue */
export function readSteerMode(storage: SettingStorage | null): SteerMode {
  try {
    return storage?.getItem(MODE_KEY) === "steer" ? "steer" : "queue";
  } catch {
    return "queue";
  }
}

export function saveSteerMode(storage: SettingStorage | null, mode: SteerMode): boolean {
  if (storage === null) {
    return false;
  }

  try {
    if (mode === "queue") {
      storage.removeItem(MODE_KEY);
    } else {
      storage.setItem(MODE_KEY, mode);
    }
  } catch {
    return false;
  }

  listeners.forEach((listener) => listener());
  return true;
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  window.addEventListener("storage", listener);

  return () => {
    listeners.delete(listener);
    window.removeEventListener("storage", listener);
  };
}

export function useSteerMode(): SteerMode {
  return useSyncExternalStore(subscribe, () => readSteerMode(deviceStorage()));
}
