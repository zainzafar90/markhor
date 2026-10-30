import assert from "node:assert/strict";
import { test } from "node:test";

import type { SettingStorage } from "../settings/device-storage.ts";
import { loadSpeed, nextSpeed, saveSpeed, speedLabel } from "./voice-speed.ts";

function storageWith(value: string | null): SettingStorage {
  const held = new Map<string, string>(value === null ? [] : [["markhor.read-aloud-speed", value]]);

  return {
    getItem: (key) => held.get(key) ?? null,
    setItem: (key, next) => void held.set(key, next),
    removeItem: (key) => void held.delete(key),
  };
}

test("nothing saved reads as normal speed with no problem", () => {
  assert.deepEqual(loadSpeed(storageWith(null)), { speed: 1, problem: false });
});

test("a saved speed inside 0.8 to 2 comes back as saved", () => {
  assert.deepEqual(loadSpeed(storageWith("1.5")), { speed: 1.5, problem: false });
  assert.deepEqual(loadSpeed(storageWith("0.8")), { speed: 0.8, problem: false });
  assert.deepEqual(loadSpeed(storageWith("2")), { speed: 2, problem: false });
});

test("a saved speed outside the range is reported, not silently clamped", () => {
  assert.deepEqual(loadSpeed(storageWith("9")), { speed: 1, problem: true });
  assert.deepEqual(loadSpeed(storageWith("0.1")), { speed: 1, problem: true });
});

test("text or a non-finite number in storage is reported as a problem", () => {
  assert.deepEqual(loadSpeed(storageWith("fast")), { speed: 1, problem: true });
  assert.deepEqual(loadSpeed(storageWith("Infinity")), { speed: 1, problem: true });
  assert.deepEqual(loadSpeed(storageWith("")), { speed: 1, problem: true });
});

test("blocked storage reads as nothing saved and refuses to save", () => {
  assert.deepEqual(loadSpeed(null), { speed: 1, problem: false });
  assert.equal(saveSpeed(null, 1.5), false);
});

test("a saved speed survives a reload", () => {
  const storage = storageWith(null);

  assert.equal(saveSpeed(storage, 1.75), true);
  assert.deepEqual(loadSpeed(storage), { speed: 1.75, problem: false });
});

test("saving a speed outside the range is refused", () => {
  const storage = storageWith(null);

  assert.throws(() => saveSpeed(storage, 3), /outside/);
  assert.deepEqual(loadSpeed(storage), { speed: 1, problem: false });
});

test("a storage that throws on write reports not saved", () => {
  const storage: SettingStorage = {
    getItem: () => null,
    setItem: () => {
      throw new Error("quota");
    },
    removeItem: () => {},
  };

  assert.equal(saveSpeed(storage, 1.25), false);
});

test("the speed button steps up through the presets and wraps from fastest to slowest", () => {
  assert.equal(nextSpeed(0.8), 1);
  assert.equal(nextSpeed(1), 1.25);
  assert.equal(nextSpeed(1.75), 2);
  assert.equal(nextSpeed(2), 0.8);
});

test("a speed between presets steps to the next faster preset", () => {
  assert.equal(nextSpeed(1.1), 1.25);
});

test("the label drops a trailing zero", () => {
  assert.equal(speedLabel(1), "1×");
  assert.equal(speedLabel(1.25), "1.25×");
  assert.equal(speedLabel(0.8), "0.8×");
});
