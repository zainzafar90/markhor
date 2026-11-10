import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";
import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import type { PreviewWidth } from "../preview-more-items.ts";

const WIDTH_KEY = "markhor.preview.width";

export const PREVIEW_WIDTHS: readonly PreviewWidth[] = ["full", "tablet", "phone"];

/* unknown or unreadable value means full */
export function readPreviewWidth(storage: SettingStorage | null): PreviewWidth {
  const stored = readKey(storage, WIDTH_KEY);

  return PREVIEW_WIDTHS.find((width) => width === stored) ?? "full";
}

const store = createDeviceStore(() => readPreviewWidth(deviceStorage()));

export function savePreviewWidth(storage: SettingStorage | null, width: PreviewWidth): boolean {
  const saved = writeKey(storage, WIDTH_KEY, width === "full" ? null : width);

  if (saved) {
    store.refresh();
  }

  return saved;
}

export function usePreviewWidth(): PreviewWidth {
  return useSyncExternalStore(store.subscribe, store.get);
}
