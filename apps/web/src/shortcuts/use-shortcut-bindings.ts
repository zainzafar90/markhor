import { useSyncExternalStore } from "react";

import { deviceStorage } from "../markdown/code-run-setting.ts";
import { IS_MAC } from "../palette/use-palette-hotkey.ts";
import type { ActionId } from "./shortcut-actions.ts";
import type { CollisionEnv } from "./shortcut-collision.ts";
import { createDeviceStore } from "../settings/device-setting-store.ts";
import {
  loadBindings,
  resetBinding,
  saveBinding,
  type Loaded,
  type SaveResult,
} from "./shortcut-store.ts";

/* the app injects __zenroShell; a tab never has it */
export function currentShortcutEnv(): CollisionEnv {
  return {
    platform: IS_MAC ? "mac" : "other",
    desktopApp: Reflect.get(window, "__zenroShell") !== undefined,
  };
}

const store = createDeviceStore(() => loadBindings(deviceStorage(), currentShortcutEnv()));

export function useShortcutBindings(): Loaded {
  return useSyncExternalStore(store.subscribe, store.get);
}

export function resetShortcut(id: ActionId): SaveResult {
  const result = resetBinding(deviceStorage(), id);

  if (result.ok) {
    store.refresh();
  }

  return result;
}

/* text null clears the binding to Unassigned */
export function saveShortcut(id: ActionId, text: string | null): SaveResult {
  const result = saveBinding(deviceStorage(), id, text, currentShortcutEnv());

  if (result.ok) {
    store.refresh();
  }

  return result;
}
