import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";

const KEY = "markhor.snooze.presets";
const MINUTE_MS = 60 * 1000;

export const MAX_SNOOZE_PRESETS = 4;
export const MIN_SNOOZE_MINUTES = 1;
export const MAX_SNOOZE_MINUTES = 7 * 24 * 60;
export const DEFAULT_SNOOZE_MINUTES: readonly number[] = [60, 240];

const UNIT_MINUTES: Record<string, number> = { m: 1, h: 60, d: 1440 };
const TOKEN = /^(\d{1,5})\s*([mhd]?)$/i;

export type SnoozeParse = { kind: "ok"; minutes: number[] } | { kind: "invalid"; message: string };

function tokenMinutes(token: string): number | null {
  const match = TOKEN.exec(token.trim());

  if (match === null) {
    return null;
  }

  const unit = UNIT_MINUTES[(match[2] ?? "").toLowerCase() || "m"] ?? 1;

  return Number(match[1]) * unit;
}

/* "30m, 1h, 2d"; bare numbers are minutes */
export function parseSnoozeInput(input: string): SnoozeParse {
  const tokens = input
    .split(",")
    .map((token) => token.trim())
    .filter((token) => token !== "");
  const minutes: number[] = [];

  for (const token of tokens) {
    const value = tokenMinutes(token);

    if (value === null) {
      return { kind: "invalid", message: `"${token}" is not a duration. Try 30m, 2h or 1d.` };
    }

    if (value < MIN_SNOOZE_MINUTES || value > MAX_SNOOZE_MINUTES) {
      return { kind: "invalid", message: `"${token}" must be between 1 minute and 7 days.` };
    }

    minutes.push(value);
  }

  const unique = [...new Set(minutes)].toSorted((a, b) => a - b);

  if (unique.length > MAX_SNOOZE_PRESETS) {
    return { kind: "invalid", message: `Use at most ${MAX_SNOOZE_PRESETS} durations.` };
  }

  return { kind: "ok", minutes: unique };
}

function plural(count: number, unit: string): string {
  return `${count} ${unit}${count === 1 ? "" : "s"}`;
}

export function snoozeDurationLabel(minutes: number): string {
  if (minutes % 1440 === 0) {
    return plural(minutes / 1440, "day");
  }

  if (minutes % 60 === 0) {
    return plural(minutes / 60, "hour");
  }

  return plural(minutes, "minute");
}

/* the field text: 30m, 2h, 1d */
export function formatSnoozeInput(minutes: readonly number[]): string {
  return minutes
    .map((value) => {
      if (value % 1440 === 0) {
        return `${value / 1440}d`;
      }

      return value % 60 === 0 ? `${value / 60}h` : `${value}m`;
    })
    .join(", ");
}

export function snoozeAfter(minutes: number, now: number): string {
  return new Date(now + minutes * MINUTE_MS).toISOString();
}

/* a bad stored value reads as the defaults */
function readPresets(storage: SettingStorage | null): readonly number[] {
  const raw = readKey(storage, KEY);

  if (raw === null) {
    return DEFAULT_SNOOZE_MINUTES;
  }

  const parsed = parseSnoozeInput(raw);

  return parsed.kind === "ok" && parsed.minutes.length > 0
    ? parsed.minutes
    : DEFAULT_SNOOZE_MINUTES;
}

export const snoozePresetStore = createDeviceStore(() => readPresets(deviceStorage()));

/* null input restores the defaults; false: not saved */
export function saveSnoozePresets(minutes: readonly number[] | null): boolean {
  const value = minutes === null ? null : formatSnoozeInput(minutes);
  const saved = writeKey(deviceStorage(), KEY, value);

  snoozePresetStore.refresh();

  return saved;
}
