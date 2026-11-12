import assert from "node:assert/strict";
import { test } from "node:test";

import { sendTarget } from "./send-route.ts";

const HERE = "env-here";
const PEER = "env-peer";

test("a chat loaded from this server sends here", () => {
  assert.deepEqual(sendTarget(HERE, HERE), { kind: "ok", environmentId: HERE });
});

test("offline, the chat's saved server is the target", () => {
  assert.deepEqual(sendTarget(null, PEER), { kind: "ok", environmentId: PEER });
});

test("a peer chat never routes to the live server", () => {
  assert.equal(sendTarget(HERE, PEER).kind, "refused");
});

test("a chat no server has vouched for is not sent", () => {
  assert.equal(sendTarget(HERE, null).kind, "refused");
  assert.equal(sendTarget(null, null).kind, "refused");
});
