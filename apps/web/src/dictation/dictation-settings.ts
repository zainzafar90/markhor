import type { SettingStorage } from "../settings/device-storage.ts";

const KEY = "markhor.dictation";

export type DictationSettings = {
  showMic: boolean;
  /* opt in; audio goes to browser service */
  browserSpeech: boolean;
  /* null: the system language */
  language: string | null;
};

export const DICTATION_DEFAULTS: DictationSettings = {
  showMic: true,
  browserSpeech: false,
  language: null,
};

const FLAGS = ["showMic", "browserSpeech"] as const;

/* "*" means the whole saved value was unreadable */
export type Loaded = { settings: DictationSettings; problems: string[] };

const LANGUAGE_TAG = /^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8}){0,3}$/;

/* tag reaches native speech code; keep plain */
export function isLanguageTag(value: string): boolean {
  return LANGUAGE_TAG.test(value);
}

function parse(raw: string): Loaded {
  const value: unknown = JSON.parse(raw);

  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("not an object");
  }

  const problems: string[] = [];
  const language: unknown = Reflect.get(value, "language");
  const settings = { ...DICTATION_DEFAULTS };

  for (const key of FLAGS) {
    const flag: unknown = Reflect.get(value, key);

    if (typeof flag === "boolean") {
      settings[key] = flag;
    } else if (flag !== undefined) {
      problems.push(key);
    }
  }

  if (typeof language === "string" && isLanguageTag(language)) {
    settings.language = language;
  } else if (language !== undefined && language !== null) {
    problems.push("language");
  }

  return { settings, problems };
}

export function loadDictationSettings(storage: SettingStorage | null): Loaded {
  try {
    const raw = storage?.getItem(KEY) ?? null;

    return raw === null ? { settings: DICTATION_DEFAULTS, problems: [] } : parse(raw);
  } catch (error) {
    console.warn("markhor: dictation settings unreadable", error);
    return { settings: DICTATION_DEFAULTS, problems: ["*"] };
  }
}

export function saveDictationSettings(
  storage: SettingStorage | null,
  settings: DictationSettings,
): boolean {
  if (storage === null) {
    return false;
  }

  try {
    storage.setItem(KEY, JSON.stringify(settings));
    return true;
  } catch (error) {
    console.warn("markhor: dictation settings not saved", error);
    return false;
  }
}
