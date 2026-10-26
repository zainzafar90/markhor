import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { Decode, HttpCall } from "../api/http-call.ts";
import { createHttpTransferApi } from "./transfer-api.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

const CHAT = "01920000-0000-7000-8000-00000000c001";

const TRANSFER = "01920000-0000-7000-8000-00000000f001";

type Seen = { method: string; path: string; body: unknown; decode: Decode<unknown> };

function recorder(): { call: HttpCall; seen: Seen[] } {
  const seen: Seen[] = [];
  const call: HttpCall = (method, path, decode, body) => {
    seen.push({ method, path, body, decode });

    return Promise.resolve({ kind: "unknown", reason: "recorded" });
  };

  return { call, seen };
}

function fixture(name: string): string {
  return readFileSync(new URL(name, FIXTURES), "utf8");
}

const MACHINES = {
  source: { kind: "local" },
  target: { kind: "peer", peer_id: "mac" },
} as const;

test("a dry run posts the chat and both machines to the hub's preview route", () => {
  const { call, seen } = recorder();
  const body = { conversation_id: CHAT, ...MACHINES };

  void createHttpTransferApi(call).previewMove(body);

  assert.equal(seen[0]?.method, "POST");
  assert.equal(seen[0]?.path, "/v1/transfers/preview");
  assert.deepEqual(seen[0]?.body, body);
  assert.equal(seen[0]?.decode(fixture("reply-transfer-preview.json")).ok, true);
  assert.equal(seen[0]?.decode(fixture("reply-transfer-preview-refused.json")).ok, true);
  assert.equal(seen[0]?.decode('{"environment_id":"x"}').ok, false);
});

test("a move posts the transfer id with the chat and machines", () => {
  const { call, seen } = recorder();
  const body = { transfer_id: TRANSFER, conversation_id: CHAT, ...MACHINES };

  void createHttpTransferApi(call).startMove(body);

  assert.equal(seen[0]?.method, "POST");
  assert.equal(seen[0]?.path, "/v1/transfers");
  assert.deepEqual(seen[0]?.body, body);
  assert.equal(seen[0]?.decode(fixture("reply-transfer-view.json")).ok, true);
});

test("reading a move is a GET with no body", () => {
  const { call, seen } = recorder();

  void createHttpTransferApi(call).getMove(TRANSFER);

  assert.equal(seen[0]?.method, "GET");
  assert.equal(seen[0]?.path, `/v1/transfers/${TRANSFER}`);
  assert.equal(seen[0]?.body, undefined);
});

test("resolve and cancel post an empty body to the move's own routes", () => {
  const { call, seen } = recorder();
  const api = createHttpTransferApi(call);

  void api.resolveMove(TRANSFER);
  void api.cancelMove(TRANSFER);

  assert.deepEqual(
    seen.map((each) => [each.method, each.path, each.body]),
    [
      ["POST", `/v1/transfers/${TRANSFER}/resolve`, {}],
      ["POST", `/v1/transfers/${TRANSFER}/cancel`, {}],
    ],
  );
});

test("a transfer id is escaped so it cannot change the route", () => {
  const { call, seen } = recorder();

  void createHttpTransferApi(call).getMove("a/../b");

  assert.equal(seen[0]?.path, "/v1/transfers/a%2F..%2Fb");
});
