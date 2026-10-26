import type { SettingStorage } from "../settings/device-storage.ts";
import { SILENCE_MS } from "./voice-mode-rules.ts";

const KEY = "zenro.voice-mode";

export const SILENCE_CHOICES: readonly number[] = [800, SILENCE_MS, 2_000];

export type VoiceModeSettings = {
  /* quiet after words that ends speech */
  silenceMs: number;
  tones: boolean;
};

export const VOICE_MODE_DEFAULTS: VoiceModeSettings = { silenceMs: SILENCE_MS, tones: true };

/* "*" means the whole saved value was unreadable */
export type LoadedVoiceMode = { settings: VoiceModeSettings; problems: string[] };

function parse(raw: string): LoadedVoiceMode {
  const value: unknown = JSON.parse(raw);

  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("not an object");
  }

  const problems: string[] = [];
  const settings = { ...VOICE_MODE_DEFAULTS };
  const silenceMs: unknown = Reflect.get(value, "silenceMs");
  const tones: unknown = Reflect.get(value, "tones");

  if (typeof silenceMs === "number" && SILENCE_CHOICES.includes(silenceMs)) {
    settings.silenceMs = silenceMs;
  } else if (silenceMs !== undefined) {
    problems.push("silenceMs");
  }

  if (typeof tones === "boolean") {
    settings.tones = tones;
  } else if (tones !== undefined) {
    problems.push("tones");
  }

  return { settings, problems };
}

export function loadVoiceModeSettings(storage: SettingStorage | null): LoadedVoiceMode {
  try {
    const raw = storage?.getItem(KEY) ?? null;

    return raw === null ? { settings: VOICE_MODE_DEFAULTS, problems: [] } : parse(raw);
  } catch (error) {
    console.warn("zenro: voice mode settings unreadable", error);

    return { settings: VOICE_MODE_DEFAULTS, problems: ["*"] };
  }
}

/* false when this browser would not keep it */
export function saveVoiceModeSettings(
  storage: SettingStorage | null,
  settings: VoiceModeSettings,
): boolean {
  if (storage === null) {
    return false;
  }

  try {
    storage.setItem(KEY, JSON.stringify(settings));

    return true;
  } catch (error) {
    console.warn("zenro: voice mode settings not saved", error);

    return false;
  }
}
