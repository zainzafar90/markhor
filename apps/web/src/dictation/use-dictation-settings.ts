import { useSyncExternalStore } from "react";

import { deviceStorage } from "../markdown/code-run-setting.ts";
import { createDeviceStore } from "../shortcuts/device-setting-store.ts";
import {
  loadDictationSettings,
  saveDictationSettings,
  type DictationSettings,
  type Loaded,
} from "./dictation-settings.ts";

const store = createDeviceStore(() => loadDictationSettings(deviceStorage()));

export function useDictationSettings(): Loaded {
  return useSyncExternalStore(store.subscribe, store.get);
}

/* false when this browser would not save it */
export function changeDictationSettings(next: DictationSettings): boolean {
  const saved = saveDictationSettings(deviceStorage(), next);

  store.refresh();
  return saved;
}
