import { createDeviceStore } from "../../settings/device-setting-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";
import { DEFAULT_FONT, loadFont, saveFont } from "../terminal-size.ts";

export const terminalSizeStore = createDeviceStore(() => loadFont(deviceStorage()));

/* false: this browser would not save it */
export function saveTerminalSize(size: number): boolean {
  try {
    saveFont(deviceStorage(), size);
  } catch (error) {
    console.warn("markhor: terminal size not saved", error);

    return false;
  }

  terminalSizeStore.refresh();

  return deviceStorage() !== null;
}

export function resetTerminalSize(): boolean {
  return saveTerminalSize(DEFAULT_FONT);
}
