import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";
import { deviceStorage, type SettingStorage } from "../settings/device-storage.ts";

const FAMILY_KEY = "markhor.terminal.family";
const MAX_NAMES = 4;
const MAX_NAME = 64;

/* names reach CSS: letters, digits, space, .+_- */
function cleanName(name: string): string {
  return name
    .replace(/[^\w .+-]/g, "")
    .trim()
    .slice(0, MAX_NAME)
    .trim();
}

export function parseFamilies(input: string): string[] {
  return input
    .split(",")
    .map(cleanName)
    .filter((name) => name !== "")
    .slice(0, MAX_NAMES);
}

/* the user's fonts first, then the base stack */
export function terminalFamily(custom: string, base: string): string {
  const names = parseFamilies(custom).map((name) => `"${name}"`);

  return names.length === 0 ? base : `${names.join(", ")}, ${base}`;
}

export function readFamily(storage: SettingStorage | null): string {
  return parseFamilies(readKey(storage, FAMILY_KEY) ?? "").join(", ");
}

export const familyStore = createDeviceStore(() => readFamily(deviceStorage()));

/* false: this browser would not save it */
export function saveFamily(input: string): boolean {
  const value = parseFamilies(input).join(", ");
  const saved = writeKey(deviceStorage(), FAMILY_KEY, value === "" ? null : value);

  familyStore.refresh();

  return saved;
}
