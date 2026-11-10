import assert from "node:assert/strict";
import { test } from "node:test";

import { onWindowCaptureRequest, requestWindowCapture } from "./window-capture-request.ts";

const MAIN = { envKey: "e1", conversationId: "main" };
const SIDE = { envKey: "e1", conversationId: "side" };

test("a request reaches its composer until it unsubscribes", () => {
  let calls = 0;
  const off = onWindowCaptureRequest(MAIN, () => (calls += 1));

  requestWindowCapture(MAIN);
  off();
  requestWindowCapture(MAIN);
  assert.equal(calls, 1);
});

test("a side chat registered first does not take the main chat's request", () => {
  const calls: string[] = [];
  const offSide = onWindowCaptureRequest(SIDE, () => calls.push("side"));
  const offMain = onWindowCaptureRequest(MAIN, () => calls.push("main"));

  requestWindowCapture(MAIN);
  offMain();
  offSide();
  assert.deepEqual(calls, ["main"]);
});

test("a request for a chat nobody shows is dropped", () => {
  const calls: string[] = [];
  const off = onWindowCaptureRequest(MAIN, () => calls.push("main"));

  requestWindowCapture({ envKey: "e2", conversationId: "main" });
  requestWindowCapture({ envKey: "e1", conversationId: "other" });
  off();
  assert.deepEqual(calls, []);
});
