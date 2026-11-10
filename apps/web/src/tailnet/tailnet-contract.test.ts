import assert from "node:assert/strict";
import { test } from "node:test";

import { readTailnetHttps } from "./tailnet-contract.ts";

test("reads a state with an address", () => {
  const state = readTailnetHttps({
    phase: "on",
    address: "https://box.tail1.ts.net",
    message: null,
  });

  assert.equal(state.phase, "on");
  assert.equal(state.address, "https://box.tail1.ts.net");
});

test("reads a blocked state with words", () => {
  const state = readTailnetHttps({
    phase: "https_disabled",
    address: null,
    message: "Turn it on.",
  });

  assert.equal(state.message, "Turn it on.");
});

test("refuses unknown phases and non-https addresses", () => {
  assert.throws(() => readTailnetHttps({ phase: "maybe", address: null, message: null }));
  assert.throws(() =>
    readTailnetHttps({ phase: "on", address: "javascript:alert(1)", message: null }),
  );
  assert.throws(() => readTailnetHttps({ phase: "on", address: "http://a.ts.net", message: null }));
});
