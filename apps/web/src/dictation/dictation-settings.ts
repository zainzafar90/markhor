import type { SettingStorage } from "../markdown/code-run-setting.ts";

const KEY = "zenro.dictation";

export type DictationSettings = {
  showMic: boolean;
  /* opt in: the browser sends audio to its own speech service */
  browserSpeech: boolean;
  /* null: the system language */
  language: string | null;
};

export const DICTATION_DEFAULTS: DictationSettings = {
  showMic: true,
  browserSpeech: false,
  language: null,
};

/* "*" means the whole saved value was unreadable */
export type Loaded = { settings: DictationSettings; problems: string[] };

const LANGUAGE_TAG = /^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8}){0,3}$/;

/* the tag reaches the app's speech code, so keep it plain */
export function isLanguageTag(value: string): boolean {
  return LANGUAGE_TAG.test(value);
}

function parse(raw: string): Loaded {
  const value: unknown = JSON.parse(raw);

  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("not an object");
  }

  const problems: string[] = [];
  const showMic: unknown = Reflect.get(value, "showMic");
  const browserSpeech: unknown = Reflect.get(value, "browserSpeech");
  const language: unknown = Reflect.get(value, "language");
  const settings = { ...DICTATION_DEFAULTS };

  if (typeof showMic === "boolean") {
    settings.showMic = showMic;
  } else if (showMic !== undefined) {
    problems.push("showMic");
  }

  if (typeof browserSpeech === "boolean") {
    settings.browserSpeech = browserSpeech;
  } else if (browserSpeech !== undefined) {
    problems.push("browserSpeech");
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
    console.warn("zenro: dictation settings unreadable", error);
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
    console.warn("zenro: dictation settings not saved", error);
    return false;
  }
}
