// The browser recomputes the server's submitted-intent fingerprint with
// WebCrypto. The vector below is produced by the Rust server
// (crates/intake/tests/fingerprint_vector.rs), so the two must agree.

import assert from "node:assert/strict";
import { test } from "node:test";
import { freezeIntent, intentFingerprint } from "../src/intake/submission.ts";
import { TARGET, bindingFor, serverFingerprint } from "./helpers/fakes.mjs";

const VECTOR_TEXT = 'Quote " backslash \\ newline\n tab\t ctrl\u0001 emoji \u{1F642} sep  end';
const VECTOR_FINGERPRINT = "bd07618ea601f6257afc6062ec929429e1a10d2a01a0e0b0ad2f39437e2d5778";

test("matches the fingerprint the Rust server computes for the published vector", async () => {
  assert.equal(
    await intentFingerprint("conv-browser", "queue_next", VECTOR_TEXT),
    VECTOR_FINGERPRINT,
  );
});

test("frozen intents carry the fingerprint of exactly their text and conversation", async () => {
  const record = await freezeIntent(bindingFor(TARGET), "hello", "cmd-1");
  assert.equal(record.fingerprint, serverFingerprint(TARGET.conversationId, "hello"));
  const other = await freezeIntent(bindingFor(TARGET), "hello ", "cmd-2");
  assert.notEqual(other.fingerprint, record.fingerprint, "whitespace is part of the intent");
});
