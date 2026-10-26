import { useSyncExternalStore } from "react";

import { createDeviceStore } from "../settings/device-setting-store.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import {
  loadVoiceModeSettings,
  saveVoiceModeSettings,
  type LoadedVoiceMode,
  type VoiceModeSettings,
} from "./voice-mode-settings.ts";

const store = createDeviceStore(() => loadVoiceModeSettings(deviceStorage()));

export function useVoiceModeSettings(): LoadedVoiceMode {
  return useSyncExternalStore(store.subscribe, store.get);
}

/* false when this browser would not save it */
export function changeVoiceModeSettings(next: VoiceModeSettings): boolean {
  const saved = saveVoiceModeSettings(deviceStorage(), next);

  store.refresh();

  return saved;
}
