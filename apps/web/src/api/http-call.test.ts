import assert from "node:assert/strict";
import { mock, test } from "node:test";

import { fail } from "../contract/contract-reader.ts";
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
  mock.method(console, "warn", () => {});

  const call = createHttpCall(OPTIONS, async () => {
    throw new TypeError("Failed to fetch http://127.0.0.1:7420/v1/events?after=3&token=abc");
  });
  const result = await call("GET", "/v1/events", decode);

  assert.deepEqual(result, {
    kind: "unknown",
    reason: "network error: Failed to fetch http://127.0.0.1:7420/v1/events?[hidden]",
  });
});

test("a reply that fails the contract is unknown and unreadable, and is logged", async () => {
  const warn = mock.method(console, "warn", () => {});
  const strict = json((): never => fail("body", "id is not a string"));
  const call = createHttpCall(OPTIONS, async () => new Response("{}", { status: 200 }));
  const result = await call("GET", "/v1/x", strict);

  assert.ok(result.kind === "unknown");
  assert.equal(result.unreadable, true);
  assert.match(result.reason, /^HTTP 200 with invalid body/);
  assert.equal(warn.mock.callCount(), 1);
  warn.mock.restore();
});

test("a timeout stays an unknown outcome that is not unreadable", async () => {
  const warn = mock.method(console, "warn", () => {});
  const call = createHttpCall(OPTIONS, async () => {
    throw new DOMException("timed out", "TimeoutError");
  });
  const result = await call("POST", "/v1/x", decode, {});

  assert.deepEqual(result, { kind: "unknown", reason: "request timed out" });
  warn.mock.restore();
});
