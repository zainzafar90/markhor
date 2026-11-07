import assert from "node:assert/strict";
import { test } from "node:test";

import { onHost, startDecision } from "./connector-sign-in-plan.ts";

test("sign-in is offered only on the host", () => {
  assert.equal(onHost("https://far.example"), false);
  assert.equal(onHost("http://127.0.0.1:7420"), true);
  assert.equal(onHost("http://100.64.0.2:7420"), false);
  assert.equal(onHost("http://127.0.0.1:7420/v1/peers/mac"), false);
});

test("a blocked pop-up never starts the login", () => {
  assert.equal(startDecision({ desktop: false, blankTab: false }), "blocked");
  assert.equal(startDecision({ desktop: false, blankTab: true }), "start");
  assert.equal(startDecision({ desktop: true, blankTab: false }), "start");
});
