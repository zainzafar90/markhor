import assert from "node:assert/strict";
import { test } from "node:test";

import { createHttpCall, json } from "./http-call.ts";

const OPTIONS = { baseUrl: "http://127.0.0.1:7420", token: () => "t" };

const decode = json((value) => value);

test("server error text reaches the UI without secrets", async () => {
  const body = JSON.stringify({
    environment_id: null,
    error: "invalid",
    message: "git failed: https://zain:ghp_abcdefghijklmnopqrstuvwxyz0123@github.com/z/r.git",
  });
  const call = createHttpCall(OPTIONS, async () => new Response(body, { status: 422 }));
  const result = await call("GET", "/v1/x", decode);

  assert.ok(result.kind === "rejected");
  assert.equal(result.error.message, "git failed: https://[hidden]@github.com/z/r.git");
});

test("a network error keeps its reason, minus the query string", async () => {
  const call = createHttpCall(OPTIONS, async () => {
    throw new TypeError("Failed to fetch http://127.0.0.1:7420/v1/events?after=3&token=abc");
  });
  const result = await call("GET", "/v1/events", decode);

  assert.deepEqual(result, {
    kind: "unknown",
    reason: "network error: Failed to fetch http://127.0.0.1:7420/v1/events?[hidden]",
  });
});
