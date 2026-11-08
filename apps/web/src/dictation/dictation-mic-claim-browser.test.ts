import assert from "node:assert/strict";
import { test } from "node:test";

import { createMicClaims } from "../voice/voice-mode-mic.ts";
import {
  browserRecognizer,
  type BrowserRecognition,
  type RecognitionEvent,
} from "./dictation-browser.ts";
import { claimingMic } from "./dictation-mic-claim.ts";
import { STOP_GRACE_MS } from "./dictation-take.ts";

function setup(abort: () => void = () => {}) {
  const listeners: ((event: RecognitionEvent) => void)[] = [];
  const recognition: BrowserRecognition = {
    lang: "",
    continuous: false,
    interimResults: false,
    addEventListener: (_type, listener) => void listeners.push(listener),
    start() {},
    stop() {},
    abort,
  };
  const fire = (event: RecognitionEvent): void => listeners.forEach((listener) => listener(event));
  const claims = createMicClaims();
  const take = claimingMic(
    browserRecognizer(() => recognition),
    claims,
  ).start({ language: null }, () => {});

  return { claims, fire, take };
}

const settle = (): Promise<void> => new Promise((resolve) => setImmediate(resolve));

test("voice cannot claim the mic after a browser error until the browser's end event", async () => {
  const { claims, fire } = setup();

  fire({ type: "error", error: "network" });
  await settle();

  assert.equal(claims.claim("voice"), null, "the capture is still closing");

  fire({ type: "end" });
  await settle();

  assert.equal(claims.owner(), null);
});

test("a cancel that times out keeps the claim until the late end event", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const { claims, fire, take } = setup();
  const closing = take.cancel();

  context.mock.timers.tick(STOP_GRACE_MS);
  assert.equal(await closing, false);
  await settle();
  assert.equal(claims.claim("voice"), null, "cancel was not confirmed");

  fire({ type: "end" });
  await settle();

  assert.equal(claims.owner(), null);
});

test("an abort that throws keeps the claim until the real end event", async (context) => {
  const errors = context.mock.method(console, "error", () => {});
  const { claims, fire, take } = setup(() => {
    throw new Error("not running");
  });

  assert.equal(await take.cancel(), false);
  await settle();

  assert.equal(errors.mock.callCount(), 1);
  assert.equal(claims.claim("voice"), null, "capture state is uncertain");

  fire({ type: "end" });
  await settle();

  assert.equal(claims.owner(), null);
});
