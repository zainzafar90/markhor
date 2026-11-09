import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readEvent } from "../run/event-contract.ts";
import { readErrorReply } from "../conversation/reply-contract.ts";
import { readPrDetail } from "./pull-request-detail-contract.ts";
import { readPrWriteRequest } from "./pull-request-fixture-kit.ts";

const DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): Record<string, unknown> {
  const value: unknown = JSON.parse(readFileSync(new URL(`${name}.json`, DIR), "utf8"));

  assert.ok(typeof value === "object" && value !== null && !Array.isArray(value));

  return Object.fromEntries(Object.entries(value));
}

function replaceAt(root: unknown, keys: string[], value: unknown): void {
  let node = root;

  for (const key of keys.slice(0, -1)) {
    node = typeof node === "object" && node !== null ? Reflect.get(node, key) : undefined;
  }

  const last = keys.at(-1);

  assert.ok(typeof node === "object" && node !== null && last !== undefined);
  Reflect.set(node, last, value);
}

test("a failed section keeps the other sections readable", () => {
  const detail = readPrDetail(fixture("reply-pr-detail-degraded"));

  assert.equal(detail.checks.state, "failed");
  assert.equal(detail.conversation.state, "failed");
  assert.equal(detail.files.state, "ready");
});

test("a rate limited section carries the reset time", () => {
  const detail = readPrDetail(fixture("reply-pr-detail-degraded"));

  assert.deepEqual(detail.checks.data, {
    class: "gh_rate_limited",
    reset_at: "2026-10-26T09:15:00Z",
  });
});

test("a section with an unknown state is refused, not shown as empty", () => {
  const detail = { ...fixture("reply-pr-detail"), files: { state: "empty", data: null } };

  assert.equal(parseWith(readPrDetail, detail).ok, false);
});

test("a cut that shows more than the total is refused", () => {
  const detail = fixture("reply-pr-detail-degraded");

  replaceAt(detail, ["files", "data", "cut"], { shown: 9, total: 3 });

  assert.equal(parseWith(readPrDetail, detail).ok, false);
});

test("a write kind outside the contract is refused", () => {
  const request = { ...fixture("pr-write-comment"), write: { kind: "merge" } };

  assert.equal(parseWith(readPrWriteRequest, request).ok, false);
});

test("a rerun ignores fields beyond its kind", () => {
  const rerun = fixture("pr-write-rerun");
  const extra = { ...rerun, write: { kind: "rerun", force: true } };

  assert.equal(parseWith(readPrWriteRequest, rerun).ok, true);
  assert.equal(parseWith(readPrWriteRequest, extra).ok, true);
  assert.deepEqual(readPrWriteRequest(extra), readPrWriteRequest(rerun));
});

test("the rate limit error keeps its reset time", () => {
  const reply = readErrorReply(fixture("reply-error-gh-rate-limited"));

  assert.equal(reply.reset_at, "2026-10-26T09:15:00Z");
});

test("pr.updated names the repo, number and parts to re-read", () => {
  const event = readEvent(fixture("event-pr-updated"));

  assert.equal(event.type, "pr.updated");
  assert.deepEqual(event.type === "pr.updated" ? event.data.parts : [], ["conversation", "checks"]);
});

test("a thread reports how many of its replies were cut", () => {
  const detail = readPrDetail(fixture("reply-pr-detail"));

  assert.ok(detail.conversation.state === "ready");
  assert.deepEqual(detail.conversation.data.threads[0]?.comments_cut, { shown: 2, total: 2 });
});

test("reactions read on the body, comments and reviews; old payloads read as none", () => {
  const detail = readPrDetail(fixture("reply-pr-detail"));

  assert.ok(detail.conversation.state === "ready");

  const { data } = detail.conversation;

  assert.deepEqual(data.body_reactions, [{ content: "rocket", count: 3, mine: true }]);
  assert.deepEqual(data.comments[0]?.reactions, [{ content: "eyes", count: 2, mine: false }]);
  assert.deepEqual(data.reviews[0]?.reactions, [{ content: "heart", count: 1, mine: true }]);
  assert.deepEqual(data.comments[1]?.reactions, []);
});

test("reviews report their own cut", () => {
  const detail = readPrDetail(fixture("reply-pr-detail"));

  assert.ok(detail.conversation.state === "ready");
  assert.deepEqual(detail.conversation.data.reviews_cut, { shown: 1, total: 1 });
});

test("a conversation without a reviews cut is refused, not read as complete", () => {
  const detail = fixture("reply-pr-detail");

  replaceAt(detail, ["conversation", "data", "reviews_cut"], undefined);

  assert.equal(parseWith(readPrDetail, detail).ok, false);
});

test("a long comment says its body was cut", () => {
  const detail = fixture("reply-pr-detail");

  replaceAt(detail, ["conversation", "data", "comments", "0", "body_cut"], true);

  const read = readPrDetail(detail);

  assert.ok(read.conversation.state === "ready");
  assert.equal(read.conversation.data.comments[0]?.body_cut, true);
});

test("a thread cut that shows more than the total is refused", () => {
  const detail = fixture("reply-pr-detail");

  replaceAt(detail, ["conversation", "data", "threads", "0", "comments_cut"], {
    shown: 5,
    total: 2,
  });

  assert.equal(parseWith(readPrDetail, detail).ok, false);
});
