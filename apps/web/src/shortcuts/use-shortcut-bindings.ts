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
import { persisted } from "../settings/shortcut-file-persist.ts";
import { swapBinding } from "./shortcut-swap.ts";
import { shellGlobal } from "../shell/shell-global.ts";

/* app injects __markhorShell; tabs never have it */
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

export async function resetShortcut(id: ActionId): Promise<SaveResult> {
  const result = await persisted(deviceStorage(), () =>
    resetBinding(deviceStorage(), id, currentShortcutEnv()),
  );

  if (result.ok) {
    store.refresh();
  }

  return result;
}

export async function resetAllShortcuts(): Promise<SaveResult> {
  const result = await persisted(deviceStorage(), () => resetAllBindings(deviceStorage()));

  if (result.ok) {
    store.refresh();
  }

  return result;
}

export async function swapShortcut(id: ActionId, text: string): Promise<SaveResult> {
  const result = await persisted(deviceStorage(), () =>
    swapBinding(deviceStorage(), id, text, currentShortcutEnv()),
  );

  if (result.ok) {
    store.refresh();
  }

  return result;
}

/* text null clears the binding to Unassigned */
export async function saveShortcut(id: ActionId, text: string | null): Promise<SaveResult> {
  const result = await persisted(deviceStorage(), () =>
    saveBinding(deviceStorage(), id, text, currentShortcutEnv()),
  );

  if (result.ok) {
    store.refresh();
  }

  return result;
}
