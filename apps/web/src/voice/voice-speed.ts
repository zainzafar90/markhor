import type { SettingStorage } from "../settings/device-storage.ts";

const KEY = "zenro.read-aloud-speed";

export const MIN_SPEED = 0.8;

export const MAX_SPEED = 2;

export const NORMAL_SPEED = 1;

export const SPEED_PRESETS: readonly number[] = [0.8, 1, 1.25, 1.5, 1.75, 2];

/* problem: a saved value was unreadable and normal speed stands in */
export type LoadedSpeed = { speed: number; problem: boolean };

function inRange(speed: number): boolean {
  return Number.isFinite(speed) && speed >= MIN_SPEED && speed <= MAX_SPEED;
}

export function loadSpeed(storage: SettingStorage | null): LoadedSpeed {
  try {
    const raw = storage?.getItem(KEY) ?? null;

    if (raw === null) {
      return { speed: NORMAL_SPEED, problem: false };
    }

    const speed = raw.trim() === "" ? Number.NaN : Number(raw);

    return inRange(speed) ? { speed, problem: false } : { speed: NORMAL_SPEED, problem: true };
  } catch (error) {
    console.warn("zenro: read aloud speed unreadable", error);

    return { speed: NORMAL_SPEED, problem: true };
  }
}

/* false when this browser would not keep it */
export function saveSpeed(storage: SettingStorage | null, speed: number): boolean {
  if (!inRange(speed)) {
    throw new RangeError(`speed ${speed} is outside ${MIN_SPEED} to ${MAX_SPEED}`);
  }

  if (storage === null) {
    return false;
  }

  try {
    storage.setItem(KEY, String(speed));

    return true;
  } catch (error) {
    console.warn("zenro: read aloud speed not saved", error);

    return false;
  }
}

export function nextSpeed(current: number): number {
  return SPEED_PRESETS.find((preset) => preset > current + 1e-9) ?? MIN_SPEED;
}

export function speedLabel(speed: number): string {
  return `${Number(speed.toFixed(2))}×`;
}
