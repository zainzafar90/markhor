import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";
import { parseAddress } from "../preview-address.ts";

const HOME_KEY = "markhor.preview.home";
const MAX_LENGTH = 200;

export type HomeStop = { port: number; path: string };

export type HomeCheck =
  | { kind: "ok"; stop: HomeStop }
  | { kind: "empty" }
  | { kind: "invalid"; reason: string };

/* http(s) local servers only */
export function checkHome(input: string): HomeCheck {
  const text = input.trim();

  if (text === "") {
    return { kind: "empty" };
  }

  if (text.length > MAX_LENGTH) {
    return { kind: "invalid", reason: "That address is too long." };
  }

  const parsed = parseAddress(text);

  if (parsed.kind === "invalid") {
    return { kind: "invalid", reason: parsed.reason };
  }

  if (parsed.kind === "external") {
    return { kind: "invalid", reason: "Preview opens local servers only, such as localhost:3000." };
  }

  if (parsed.port === null) {
    return { kind: "invalid", reason: "Add a port, such as 3000." };
  }

  /* re-reading adds the slash, so store it */
  const path = parsed.path.startsWith("/") ? parsed.path : `/${parsed.path}`;
  const stop = { port: parsed.port, path };

  if (homeText(stop).length > MAX_LENGTH) {
    return { kind: "invalid", reason: "That address is too long." };
  }

  return { kind: "ok", stop };
}

export function homeText(stop: HomeStop): string {
  return `localhost:${stop.port}${stop.path === "/" ? "" : stop.path}`;
}

/* bad stored value reads as none */
export function readHome(storage: SettingStorage | null): HomeStop | null {
  const check = checkHome(readKey(storage, HOME_KEY) ?? "");

  return check.kind === "ok" ? check.stop : null;
}

const store = createDeviceStore(() => readHome(deviceStorage()));

/* null clears; false when this device refused */
export function saveHome(storage: SettingStorage | null, stop: HomeStop | null): boolean {
  const saved = writeKey(storage, HOME_KEY, stop === null ? null : homeText(stop));

  if (saved) {
    store.refresh();
  }

  return saved;
}

export function useHome(): HomeStop | null {
  return useSyncExternalStore(store.subscribe, store.get);
}
