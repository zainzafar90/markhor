import assert from "node:assert/strict";
import { test } from "node:test";

import { onWindowCaptureRequest, requestWindowCapture } from "./window-capture-request.ts";

test("a request reaches a listener until it unsubscribes", () => {
  let calls = 0;
  const off = onWindowCaptureRequest(() => (calls += 1));

  requestWindowCapture();
  off();
  requestWindowCapture();
  assert.equal(calls, 1);
});

test("only the first of two listeners takes a request", () => {
  const calls: string[] = [];
  const offMain = onWindowCaptureRequest(() => calls.push("main"));
  const offSide = onWindowCaptureRequest(() => calls.push("side"));

  requestWindowCapture();
  offMain();
  offSide();
  assert.deepEqual(calls, ["main"]);
});
