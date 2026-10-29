import assert from "node:assert/strict";
import { test } from "node:test";

import { ONBOARDING_KEY, type RecordStorage } from "./onboarding-record.ts";
import { createOnboardingStore } from "./onboarding-store.ts";

/* the shared store listens for other tabs on window */
const heardOnWindow = new Set<() => void>();

Object.assign(globalThis, {
  window: {
    addEventListener: (_: string, listener: () => void) => heardOnWindow.add(listener),
    removeEventListener: (_: string, listener: () => void) => heardOnWindow.delete(listener),
  },
});

function memory(): RecordStorage & { raw(): string | null } {
  const data = new Map<string, string>();

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
    raw: () => data.get(ONBOARDING_KEY) ?? null,
  };
}

test("saving a step is kept in storage, so a reload resumes there", () => {
  const storage = memory();
  const store = createOnboardingStore(storage);

  store.save({ kind: "running", step: "agents" });

  assert.deepEqual(createOnboardingStore(storage).get(), { kind: "running", step: "agents" });
});

test("listeners hear every save, so the shell shows and hides setup at once", () => {
  const store = createOnboardingStore(memory());
  let heard = 0;
  const stop = store.subscribe(() => (heard += 1));

  store.save({ kind: "running", step: "welcome" });
  store.save({ kind: "done" });
  stop();
  store.save({ kind: "running", step: "welcome" });

  assert.equal(heard, 2);
});

test("run setup again starts a done device from welcome", () => {
  const store = createOnboardingStore(memory());

  store.save({ kind: "done" });
  store.restart();

  assert.deepEqual(store.get(), { kind: "running", step: "welcome", rerun: true });
});

test("a run started by the user is still one after a reload", () => {
  const storage = memory();

  createOnboardingStore(storage).restart();

  assert.deepEqual(createOnboardingStore(storage).get(), {
    kind: "running",
    step: "welcome",
    rerun: true,
  });
});

test("storage that refuses writes still moves the flow within this page", () => {
  const refusing: RecordStorage = {
    getItem: () => null,
    setItem: () => {
      throw new Error("quota");
    },
    removeItem: () => undefined,
  };
  const store = createOnboardingStore(refusing);

  store.save({ kind: "running", step: "project" });

  assert.deepEqual(store.get(), { kind: "running", step: "project" });
});

test("a tab that stayed open hears another tab finish setup", () => {
  const storage = memory();
  const open = createOnboardingStore(storage);
  const other = createOnboardingStore(storage);

  open.subscribe(() => undefined);
  open.save({ kind: "running", step: "agents" });
  other.save({ kind: "done" });
  heardOnWindow.forEach((listener) => listener());

  assert.deepEqual(open.get(), { kind: "done" });
});

test("a refused done write is exposed until a later save succeeds", () => {
  const storage = memory();
  let refuse = true;
  const store = createOnboardingStore({
    ...storage,
    setItem(key, value) {
      if (refuse) {
        throw new Error("quota");
      }

      storage.setItem(key, value);
    },
  });

  store.save({ kind: "done" });

  assert.equal(store.unsaved(), true);
  assert.deepEqual(store.get(), { kind: "done" });

  refuse = false;
  store.save({ kind: "done" });

  assert.equal(store.unsaved(), false);
});

test("run setup again keeps the keys card seen, so it stays shown once", () => {
  const store = createOnboardingStore(memory());

  store.save({ kind: "done", keysSeen: true });
  store.restart();

  assert.deepEqual(store.get(), {
    kind: "running",
    step: "welcome",
    rerun: true,
    keysSeen: true,
  });
});
