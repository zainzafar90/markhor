import assert from "node:assert/strict";
import { test } from "node:test";

import { frameDocument } from "./rich-diagram-frame.ts";
import { frameNonce } from "./rich-diagram-nonce.ts";

/* an http page (the documented Tailscale URL) has no randomUUID */
const insecureContext = { getRandomValues: crypto.getRandomValues.bind(crypto) };

test("a nonce is made where only getRandomValues exists", () => {
  const nonce = frameNonce(insecureContext);

  assert.match(nonce, /^[a-f0-9]{32}$/);
  assert.notEqual(nonce, frameNonce(insecureContext));
});

test("the frame document accepts the nonce", () => {
  assert.doesNotThrow(() => frameDocument("https://x.test/engine.js", frameNonce(insecureContext)));
});
