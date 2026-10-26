import assert from "node:assert/strict";
import { test } from "node:test";

import { holdScreen, type WakeLockApi } from "./voice-mode-wake-lock.ts";

function fakeApi(options: { reject?: boolean } = {}) {
  const state = { requests: 0, released: 0, resolve: () => {} };
  const api: WakeLockApi = {
    request() {
      state.requests += 1;

      if (options.reject) {
        return Promise.reject(new Error("denied"));
      }

      return Promise.resolve({
        release() {
          state.released += 1;

          return Promise.resolve();
        },
      });
    },
  };

  return { api, state };
}

test("holding asks for the screen lock and releasing gives it back", async () => {
  const { api, state } = fakeApi();
  const release = holdScreen(api);

  await Promise.resolve();
  await Promise.resolve();
  release();

  assert.equal(state.requests, 1);
  assert.equal(state.released, 1);
});

test("releasing before the lock arrives still gives it back once it does", async () => {
  const { api, state } = fakeApi();
  const release = holdScreen(api);

  release();
  await Promise.resolve();
  await Promise.resolve();

  assert.equal(state.released, 1);
});

test("releasing twice gives it back once", async () => {
  const { api, state } = fakeApi();
  const release = holdScreen(api);

  await Promise.resolve();
  await Promise.resolve();
  release();
  release();

  assert.equal(state.released, 1);
});

test("a refused lock is only a warning, voice mode goes on", async () => {
  const { api } = fakeApi({ reject: true });
  const release = holdScreen(api);

  await Promise.resolve();
  await Promise.resolve();
  release();
});

test("a device without the wake lock still returns a release", () => {
  holdScreen(null)();
});
