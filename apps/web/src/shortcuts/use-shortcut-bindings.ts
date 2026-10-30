import { useSyncExternalStore } from "react";

import { deviceStorage } from "../settings/device-storage.ts";
import { createDeviceStore } from "../settings/device-setting-store.ts";
import type { ActionId } from "./shortcut-actions.ts";
import type { CollisionEnv } from "./shortcut-collision.ts";
import { IS_MAC } from "./shortcut-platform.ts";
import {
  loadBindings,
  resetAllBindings,
  resetBinding,
  saveBinding,
  type Loaded,
  type SaveResult,
} from "./shortcut-store.ts";
import { swapBinding } from "./shortcut-swap.ts";
import { shellGlobal } from "../shell/shell-global.ts";

/* the app injects __markhorShell; a tab never has it */
export function currentShortcutEnv(): CollisionEnv {
  return {
    platform: IS_MAC ? "mac" : "other",
    desktopApp: shellGlobal() !== undefined,
  };
}

const store = createDeviceStore(() => loadBindings(deviceStorage(), currentShortcutEnv()));

export function useShortcutBindings(): Loaded {
  return useSyncExternalStore(store.subscribe, store.get);
}

export function resetShortcut(id: ActionId): SaveResult {
  const result = resetBinding(deviceStorage(), id, currentShortcutEnv());

  if (result.ok) {
    store.refresh();
  }

  return result;
}

export function resetAllShortcuts(): SaveResult {
  const result = resetAllBindings(deviceStorage());

  if (result.ok) {
    store.refresh();
  }

  return result;
}

export function swapShortcut(id: ActionId, text: string): SaveResult {
  const result = swapBinding(deviceStorage(), id, text, currentShortcutEnv());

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
