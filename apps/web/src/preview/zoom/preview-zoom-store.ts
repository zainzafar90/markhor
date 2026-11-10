import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";
import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";

const ZOOM_KEY = "markhor.preview.zoom";

export const PREVIEW_ZOOMS = [50, 75, 100, 125, 150] as const;

export type PreviewZoom = (typeof PREVIEW_ZOOMS)[number];

/* unknown or unreadable value means 100 */
export function readPreviewZoom(storage: SettingStorage | null): PreviewZoom {
  const stored = readKey(storage, ZOOM_KEY);

  return PREVIEW_ZOOMS.find((zoom) => String(zoom) === stored) ?? 100;
}

const store = createDeviceStore(() => readPreviewZoom(deviceStorage()));

export function savePreviewZoom(storage: SettingStorage | null, zoom: PreviewZoom): boolean {
  const saved = writeKey(storage, ZOOM_KEY, zoom === 100 ? null : String(zoom));

  if (saved) {
    store.refresh();
  }

  return saved;
}

export function usePreviewZoom(): PreviewZoom {
  return useSyncExternalStore(store.subscribe, store.get);
}
