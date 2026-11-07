import { deviceStorage } from "../settings/device-storage.ts";

/* envKey -> marker of the notice hidden there */
const DISMISSED_KEY = "markhor.update.dismissed";

function readAll(): Record<string, string> {
  try {
    const parsed: unknown = JSON.parse(deviceStorage()?.getItem(DISMISSED_KEY) ?? "{}");

    if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) {
      return {};
    }

    return Object.fromEntries(
      Object.entries(parsed).filter(
        (entry): entry is [string, string] => typeof entry[1] === "string",
      ),
    );
  } catch {
    return {};
  }
}

export function readDismissed(envKey: string): string | null {
  return readAll()[envKey] ?? null;
}

/* blocked storage: hidden until reload only */
export function writeDismissed(envKey: string, marker: string): void {
  try {
    deviceStorage()?.setItem(DISMISSED_KEY, JSON.stringify({ ...readAll(), [envKey]: marker }));
  } catch {
    return;
  }
}
