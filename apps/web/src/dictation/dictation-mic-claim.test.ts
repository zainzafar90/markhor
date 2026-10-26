import assert from "node:assert/strict";
import { test } from "node:test";

import { createMicClaims } from "../voice/voice-mode-mic.ts";
import type { Recognizer, RecognizerEvent, TakeHandle } from "./dictation-recognizer.ts";
import { claimingMic } from "./dictation-mic-claim.ts";

function setup() {
  const claims = createMicClaims();
  const seen: RecognizerEvent[] = [];
  const state = { finishCancel: () => {} };
  let send: ((event: RecognizerEvent) => void) | null = null;
  const handle: TakeHandle = {
    stop() {},
    cancel: () => new Promise((resolve) => (state.finishCancel = () => resolve(true))),
  };
  const inner: Recognizer = {
    kind: "mock",
    levels: true,
    start(_options, emit) {
      send = emit;

      return handle;
    },
  };
  const take = claimingMic(inner, claims).start({ language: null }, (event) => seen.push(event));

  return { claims, seen, state, take, emit: (event: RecognizerEvent) => send?.(event) };
}

test("the mic is claimed from the start call, before anything is heard", () => {
  const env = setup();

  assert.equal(env.claims.owner(), "dictation");
});

test("a held mic means the recognizer never starts and the take reports busy", () => {
  const claims = createMicClaims();
  const seen: RecognizerEvent[] = [];
  let starts = 0;
  const inner: Recognizer = {
    kind: "mock",
    levels: true,
    start() {
      starts += 1;

      return { stop() {}, cancel: () => Promise.resolve(true) };
    },
  };

  claims.claim("voice");
  claimingMic(inner, claims).start({ language: null }, (event) => seen.push(event));

  assert.equal(starts, 0);
  assert.equal(seen[0]?.kind, "failed");
  assert.equal(claims.owner(), "voice");
});

test("stopping keeps the claim until the final result", () => {
  const env = setup();

  env.take.stop();
  assert.equal(env.claims.owner(), "dictation");

  env.emit({ kind: "final", text: "hi" });
  assert.equal(env.claims.owner(), null);
});

test("a failure releases the claim", () => {
  const env = setup();

  env.emit({ kind: "failed", failure: { reason: "unavailable", message: "x" } });

  assert.equal(env.claims.owner(), null);
});

test("cancel keeps the claim until capture has closed", async () => {
  const env = setup();
  const closing = env.take.cancel();

  assert.equal(env.claims.owner(), "dictation");

  env.state.finishCancel();
  await closing;
  await Promise.resolve();

  assert.equal(env.claims.owner(), null);
});

test("a recognizer that throws on start gives the claim back", () => {
  const claims = createMicClaims();
  const inner: Recognizer = {
    kind: "mock",
    levels: true,
    start() {
      throw new Error("no mic");
    },
  };

  assert.throws(() => claimingMic(inner, claims).start({ language: null }, () => {}));
  assert.equal(claims.owner(), null);
});
