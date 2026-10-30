import assert from "node:assert/strict";
import { test } from "node:test";

import type { SettingStorage } from "../settings/device-storage.ts";
import {
  loadVoiceModeSettings,
  saveVoiceModeSettings,
  VOICE_MODE_DEFAULTS,
} from "./voice-mode-settings.ts";

function storageWith(value: string | null): SettingStorage {
  const held = new Map<string, string>(value === null ? [] : [["markhor.voice-mode", value]]);

  return {
    getItem: (key) => held.get(key) ?? null,
    setItem: (key, next) => void held.set(key, next),
    removeItem: (key) => void held.delete(key),
  };
}

test("nothing saved gives a 1.2 second pause, tones on and no problem", () => {
  assert.deepEqual(loadVoiceModeSettings(storageWith(null)), {
    settings: { silenceMs: 1_200, tones: true },
    problems: [],
  });
});

test("a saved pause and tone choice come back as saved", () => {
  const raw = JSON.stringify({ silenceMs: 2_000, tones: false });

  assert.deepEqual(loadVoiceModeSettings(storageWith(raw)).settings, {
    silenceMs: 2_000,
    tones: false,
  });
});

test("a pause that is not one of the offered lengths is reported and the default stands", () => {
  const loaded = loadVoiceModeSettings(storageWith(JSON.stringify({ silenceMs: 50 })));

  assert.equal(loaded.settings.silenceMs, VOICE_MODE_DEFAULTS.silenceMs);
  assert.deepEqual(loaded.problems, ["silenceMs"]);
});

test("a tones value that is not true or false is reported", () => {
  const loaded = loadVoiceModeSettings(storageWith(JSON.stringify({ tones: "no" })));

  assert.equal(loaded.settings.tones, true);
  assert.deepEqual(loaded.problems, ["tones"]);
});

test("saved text that is not JSON marks the whole value unreadable", () => {
  const loaded = loadVoiceModeSettings(storageWith("{nope"));

  assert.deepEqual(loaded.settings, VOICE_MODE_DEFAULTS);
  assert.deepEqual(loaded.problems, ["*"]);
});

test("blocked storage reads as defaults and refuses to save", () => {
  assert.deepEqual(loadVoiceModeSettings(null).problems, []);
  assert.equal(saveVoiceModeSettings(null, VOICE_MODE_DEFAULTS), false);
});

test("a saved choice survives a reload", () => {
  const storage = storageWith(null);

  assert.equal(saveVoiceModeSettings(storage, { silenceMs: 800, tones: false }), true);
  assert.deepEqual(loadVoiceModeSettings(storage).settings, { silenceMs: 800, tones: false });
});

test("a storage that throws on write reports not saved", () => {
  const storage: SettingStorage = {
    getItem: () => null,
    setItem: () => {
      throw new Error("quota");
    },
    removeItem: () => {},
  };

  assert.equal(saveVoiceModeSettings(storage, VOICE_MODE_DEFAULTS), false);
});
