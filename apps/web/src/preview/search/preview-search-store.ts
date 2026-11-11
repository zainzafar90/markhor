import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";
import {
  DEFAULT_SEARCH_ENGINE,
  parseSearchEngine,
  type SearchEngine,
} from "./preview-search-engines.ts";

const SEARCH_KEY = "markhor.preview.search";

/* unknown or unreadable value means default */
export function readSearchEngine(storage: SettingStorage | null): SearchEngine {
  return parseSearchEngine(readKey(storage, SEARCH_KEY));
}

const store = createDeviceStore(() => readSearchEngine(deviceStorage()));

export function saveSearchEngine(storage: SettingStorage | null, engine: SearchEngine): boolean {
  const saved = writeKey(storage, SEARCH_KEY, engine === DEFAULT_SEARCH_ENGINE ? null : engine);

  if (saved) {
    store.refresh();
  }

  return saved;
}

export function useSearchEngine(): SearchEngine {
  return useSyncExternalStore(store.subscribe, store.get);
}
