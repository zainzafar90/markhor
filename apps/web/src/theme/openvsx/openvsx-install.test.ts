import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";

import { sha256Hex } from "./openvsx-install.ts";

const BYTES = new TextEncoder().encode("plain http page");
const EXPECTED = createHash("sha256").update(BYTES).digest("hex");

test("sha256Hex matches with SubtleCrypto", async () => {
  assert.equal(await sha256Hex(BYTES), EXPECTED);
});

test("sha256Hex falls back when SubtleCrypto is missing", async () => {
  const saved = Object.getOwnPropertyDescriptor(globalThis, "crypto");

  Object.defineProperty(globalThis, "crypto", { value: {}, configurable: true });

  try {
    assert.equal(await sha256Hex(BYTES), EXPECTED);
  } finally {
    Object.defineProperty(globalThis, "crypto", saved!);
  }
});
