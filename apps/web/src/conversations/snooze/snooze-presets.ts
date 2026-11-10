import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";
import { parseAtToken, specId, type SnoozeSpec } from "./snooze-spec.ts";

const KEY = "markhor.snooze.presets";

export const MAX_SNOOZE_PRESETS = 8;
export const MIN_SNOOZE_MINUTES = 1;
export const MAX_SNOOZE_MINUTES = 7 * 24 * 60;
export const DEFAULT_SNOOZE_PRESETS: readonly SnoozeSpec[] = [
  { kind: "after", minutes: 60 },
  { kind: "after", minutes: 240 },
];

const UNIT_MINUTES: Record<string, number> = { m: 1, h: 60, d: 1440 };
const TOKEN = /^(\d{1,5})\s*([mhd]?)$/i;

export type SnoozeParse =
  | { kind: "ok"; presets: SnoozeSpec[] }
  | { kind: "invalid"; message: string };

function tokenMinutes(token: string): number | null {
  const match = TOKEN.exec(token.trim());

  if (match === null) {
    return null;
  }

  const unit = UNIT_MINUTES[(match[2] ?? "").toLowerCase() || "m"] ?? 1;

  return Number(match[1]) * unit;
}

function tokenSpec(token: string): SnoozeParse {
  const at = parseAtToken(token);

  if (at !== null) {
    return { kind: "ok", presets: [at] };
  }

  const minutes = tokenMinutes(token);

  if (minutes === null) {
    return {
      kind: "invalid",
      message: `"${token}" is not a duration. Try 30m, 2h, 1d or mon 09:00.`,
    };
  }

  if (minutes < MIN_SNOOZE_MINUTES || minutes > MAX_SNOOZE_MINUTES) {
    return { kind: "invalid", message: `"${token}" must be between 1 minute and 7 days.` };
  }

  return { kind: "ok", presets: [{ kind: "after", minutes }] };
}

/* "30m, 2h, mon 09:00"; bare numbers are minutes */
export function parseSnoozeInput(input: string): SnoozeParse {
  const tokens = input
    .split(",")
    .map((token) => token.trim())
    .filter((token) => token !== "");
  const byId = new Map<string, SnoozeSpec>();

  for (const token of tokens) {
    const parsed = tokenSpec(token);

    if (parsed.kind === "invalid") {
      return parsed;
    }

    parsed.presets.forEach((spec) => byId.set(specId(spec), spec));
  }

  if (byId.size > MAX_SNOOZE_PRESETS) {
    return { kind: "invalid", message: `Use at most ${MAX_SNOOZE_PRESETS} presets.` };
  }

  return { kind: "ok", presets: [...byId.values()] };
}

function formatSpec(spec: SnoozeSpec): string {
  if (spec.kind === "after") {
    return formatMinutes(spec.minutes);
  }

  const day = spec.day === "today" || spec.day === "tomorrow" ? spec.day : spec.day.slice(0, 3);

  return `${day} ${spec.time}`;
}

function formatMinutes(value: number): string {
  if (value % 1440 === 0) {
    return `${value / 1440}d`;
  }

  return value % 60 === 0 ? `${value / 60}h` : `${value}m`;
}

/* the field text: 30m, 2h, mon 09:00 */
export function formatSnoozeInput(presets: readonly SnoozeSpec[]): string {
  return presets.map(formatSpec).join(", ");
}

/* a bad stored value reads as the defaults */
function readPresets(storage: SettingStorage | null): readonly SnoozeSpec[] {
  const raw = readKey(storage, KEY);

  if (raw === null) {
    return DEFAULT_SNOOZE_PRESETS;
  }

  const parsed = parseSnoozeInput(raw);

  return parsed.kind === "ok" && parsed.presets.length > 0
    ? parsed.presets
    : DEFAULT_SNOOZE_PRESETS;
}

export const snoozePresetStore = createDeviceStore(() => readPresets(deviceStorage()));

/* null input restores the defaults; false: not saved */
export function saveSnoozePresets(presets: readonly SnoozeSpec[] | null): boolean {
  const value = presets === null ? null : formatSnoozeInput(presets);
  const saved = writeKey(deviceStorage(), KEY, value);

  snoozePresetStore.refresh();

  return saved;
}
