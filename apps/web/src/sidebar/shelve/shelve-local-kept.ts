import { readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";

const KEY = "markhor.shelve.kept";

export function parseKept(raw: string | null): ReadonlySet<string> {
  if (raw === null) {
    return new Set();
  }

  try {
    const value: unknown = JSON.parse(raw);

    return new Set(Array.isArray(value) ? value.filter((item) => typeof item === "string") : []);
  } catch {
    return new Set();
  }
}

export function readLocalKept(): ReadonlySet<string> {
  return parseKept(readKey(deviceStorage(), KEY));
}

/* false when the device refused to save */
export function forgetLocalKept(handled: readonly string[]): boolean {
  const left = [...readLocalKept()].filter((entry) => !handled.includes(entry));

  return writeKey(deviceStorage(), KEY, left.length === 0 ? null : JSON.stringify(left));
}
