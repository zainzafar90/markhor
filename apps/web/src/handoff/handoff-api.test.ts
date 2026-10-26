import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { Decode, HttpCall } from "../api/http-call.ts";
import { createHttpHandoffApi } from "./handoff-api.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

const CHAT = "01920000-0000-7000-8000-00000000c001";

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

test("a pick posts the switch body to the chat's agent route", async () => {
  const { call, seen } = recorder();
  const body = { harness: "codex", model: "gpt-5.5", fresh: false, last_ordinal: 43 } as const;

  await createHttpHandoffApi(call).switchAgent(CHAT, body);

  assert.equal(seen[0]?.method, "POST");
  assert.equal(seen[0]?.path, `/v1/conversations/${CHAT}/agent`);
  assert.deepEqual(seen[0]?.body, body);
});

test("the switch reply is read through the contract, so a changed shape is refused", () => {
  const { call, seen } = recorder();

  void createHttpHandoffApi(call).switchAgent(CHAT, {
    harness: "codex",
    fresh: false,
    last_ordinal: 1,
  });

  const decode = seen[0]?.decode;

  assert.equal(decode?.(fixture("reply-switch-agent.json")).ok, true);
  assert.equal(decode?.('{"environment_id":"x"}').ok, false);
});

test("the chip reads the preview with a GET that carries no body", () => {
  const { call, seen } = recorder();

  void createHttpHandoffApi(call).getHandoff(CHAT);

  assert.equal(seen[0]?.method, "GET");
  assert.equal(seen[0]?.path, `/v1/conversations/${CHAT}/handoff`);
  assert.equal(seen[0]?.body, undefined);
  assert.equal(seen[0]?.decode(fixture("reply-handoff-preview-refused.json")).ok, true);
});
