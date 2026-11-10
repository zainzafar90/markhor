import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import { parseSections, type UserSection } from "./sidebar-sections.ts";

export const SECTIONS_KEY = "markhor.sidebar.sections";

const store = createDeviceStore(() => parseSections(readKey(deviceStorage(), SECTIONS_KEY)));

/* false when the device refused to save */
export function saveSections(sections: readonly UserSection[]): boolean {
  const saved = writeKey(
    deviceStorage(),
    SECTIONS_KEY,
    sections.length === 0 ? null : JSON.stringify(sections),
  );

  store.refresh();

  return saved;
}

export function useSections(): readonly UserSection[] {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}
