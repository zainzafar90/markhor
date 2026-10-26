import assert from "node:assert/strict";
import { test } from "node:test";

import { createMicClaims } from "./voice-mode-mic.ts";

test("the first claim wins and a second owner is refused while it is held", () => {
  const claims = createMicClaims();
  const voice = claims.claim("voice");

  assert.notEqual(voice, null);
  assert.equal(claims.claim("dictation"), null);
  assert.equal(claims.owner(), "voice");
});

test("releasing frees the microphone for the other owner", () => {
  const claims = createMicClaims();

  claims.claim("voice")?.();

  assert.equal(claims.owner(), null);
  assert.notEqual(claims.claim("dictation"), null);
});

test("a late release from an old claim does not free a newer one", () => {
  const claims = createMicClaims();
  const old = claims.claim("voice");

  old?.();
  claims.claim("dictation");
  old?.();

  assert.equal(claims.owner(), "dictation");
});

test("the same owner may not claim twice", () => {
  const claims = createMicClaims();

  claims.claim("voice");

  assert.equal(claims.claim("voice"), null);
});

test("listeners hear every change of owner", () => {
  const claims = createMicClaims();
  let heard = 0;

  claims.subscribe(() => (heard += 1));
  claims.claim("voice")?.();

  assert.equal(heard, 2);
});
