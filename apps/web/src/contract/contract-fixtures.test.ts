import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { readApprovalDecision, readApprovalReply } from "./approval-contract.ts";
import { readBlock, readBlockPage } from "./block-contract.ts";
import { readSubmitCommand } from "./command-contract.ts";
import { KIT_READERS, OPTIONAL_FIELDS } from "./contract-fixture-kit.ts";
import { parseWith } from "./contract-reader.ts";
import {
  readConversationCreatedReply,
  readConversationList,
  readCreateConversation,
} from "./conversation-contract.ts";
import {
  readConversationRenamedReply,
  readRenameConversation,
} from "./conversation-rename-contract.ts";
import { readEvent } from "./event-contract.ts";
import { readResyncRequired } from "./resync-contract.ts";
import { readFingerprintVector } from "./fingerprint-contract.ts";
import {
  readAcceptedReply,
  readEnvironmentInfo,
  readErrorReply,
  readOkReply,
  readResolveCommand,
} from "./reply-contract.ts";
import { readQuestionAnswerBody, readQuestionReply } from "./question-contract.ts";
import { readSearchResults } from "./search-contract.ts";

const FIXTURE_DIR = new URL("../../../../crates/contract/fixtures/", import.meta.url);

const EXACT_READERS: Record<string, (value: unknown) => unknown> = {
  ...KIT_READERS,
  "approval-decision.json": readApprovalDecision,
  "block-approval.json": (value) => readBlock(value, "block"),
  "block-page.json": readBlockPage,
  "block-page-active-run.json": readBlockPage,
  "block-question.json": (value) => readBlock(value, "block"),
  "question-answer.json": readQuestionAnswerBody,
  "reply-question.json": readQuestionReply,
  "block-user-recovered.json": (value) => readBlock(value, "block"),
  "command-resolve.json": readResolveCommand,
  "command-submit-interrupt.json": readSubmitCommand,
  "command-submit-queue-next.json": readSubmitCommand,
  "conversation-create.json": readCreateConversation,
  "conversation-create-with-harness.json": readCreateConversation,
  "conversation-created-reply.json": readConversationCreatedReply,
  "conversation-list.json": readConversationList,
  "conversation-rename.json": readRenameConversation,
  "conversation-renamed-reply.json": readConversationRenamedReply,
  "environment.json": readEnvironmentInfo,
  "reply-accepted.json": readAcceptedReply,
  "reply-approval.json": readApprovalReply,
  "reply-replayed.json": readAcceptedReply,
  "reply-ok.json": readOkReply,
  "stream-resync-required.json": readResyncRequired,
  "search-results.json": readSearchResults,
};

function readerFor(file: string): ((value: unknown) => unknown) | undefined {
  if (file.startsWith("event-")) {
    return readEvent;
  }

  if (file.startsWith("reply-error-")) {
    return readErrorReply;
  }

  if (file.startsWith("fingerprint-vector")) {
    return readFingerprintVector;
  }

  return EXACT_READERS[file];
}

function loadFixture(file: string): unknown {
  return JSON.parse(readFileSync(new URL(file, FIXTURE_DIR), "utf8"));
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/* yields every nested object of a cloned tree */
function* objectNodes(value: unknown): Generator<Record<string, unknown>> {
  if (Array.isArray(value)) {
    for (const item of value) {
      yield* objectNodes(item);
    }
  }

  if (isObject(value)) {
    yield value;

    for (const item of Object.values(value)) {
      yield* objectNodes(item);
    }
  }
}

function mutations(
  fixture: unknown,
  optional: readonly string[],
): Array<{ label: string; value: unknown }> {
  const count = [...objectNodes(fixture)].length;
  const result: Array<{ label: string; value: unknown }> = [];

  for (let index = 0; index < count; index += 1) {
    const extra = structuredClone(fixture);
    const node = [...objectNodes(extra)][index];
    assert.ok(node);
    node["zz_unknown"] = 1;
    result.push({ label: `unknown field in node ${index}`, value: extra });

    const required = Object.keys(node).filter(
      (name) => name !== "zz_unknown" && !optional.includes(name),
    );

    for (const key of required) {
      const missing = structuredClone(fixture);
      const target = [...objectNodes(missing)][index];
      assert.ok(target);
      delete target[key];
      result.push({ label: `missing "${key}" in node ${index}`, value: missing });
    }
  }

  return result;
}

const files = readdirSync(FIXTURE_DIR).filter((file) => file.endsWith(".json"));

test("fixture directory is not empty", () => {
  assert.ok(files.length >= 35);
});

for (const file of files) {
  test(`fixture ${file} parses through its validator`, () => {
    const read = readerFor(file);
    assert.ok(read, `no validator for ${file}`);

    const parsed = parseWith(read, loadFixture(file));
    assert.equal(parsed.ok, true, parsed.ok ? "" : parsed.error);
  });

  test(`fixture ${file} rejects unknown and missing fields`, () => {
    const read = readerFor(file);
    assert.ok(read);

    for (const mutation of mutations(loadFixture(file), OPTIONAL_FIELDS[file] ?? [])) {
      assert.equal(parseWith(read, mutation.value).ok, false, `${file}: ${mutation.label}`);
    }
  });
}

test("create without harness reads as the server default", () => {
  const fixture = loadFixture("conversation-create-with-harness.json");
  assert.ok(isObject(fixture));
  delete fixture["harness"];

  assert.equal(readCreateConversation(fixture).harness, null);
  assert.equal(readCreateConversation(loadFixture("conversation-create.json")).harness, null);
  assert.equal(parseWith(readCreateConversation, { ...fixture, harness: "gpt" }).ok, false);
});

test("environment needs at least one known harness", () => {
  const fixture = loadFixture("environment.json");
  assert.ok(isObject(fixture));

  assert.deepEqual(readEnvironmentInfo(fixture).harnesses, ["claude", "codex", "pi"]);
  assert.equal(parseWith(readEnvironmentInfo, { ...fixture, harnesses: [] }).ok, false);
  assert.equal(parseWith(readEnvironmentInfo, { ...fixture, harnesses: ["gpt"] }).ok, false);
});

test("titled events carry only known sources", () => {
  const titled = ["event-conversation-titled.json", "event-conversation-titled-user.json"];
  const sources = titled.map((file) => {
    const event = readEvent(loadFixture(file));
    return event.type === "conversation.titled" ? event.data.source : null;
  });
  const fixture = loadFixture("event-conversation-titled.json");
  assert.ok(isObject(fixture) && isObject(fixture["data"]));

  assert.deepEqual(sources, ["auto", "user"]);
  const agent = { ...fixture, data: { ...fixture["data"], source: "agent" } };
  assert.equal(parseWith(readEvent, agent).ok, false);
});

test("approval readers reject values outside the contract", () => {
  const fixture = loadFixture("event-run-approval-resolved.json");
  assert.ok(isObject(fixture) && isObject(fixture["data"]));

  const pending = { ...fixture, data: { ...fixture["data"], status: "pending" } };
  assert.equal(parseWith(readEvent, pending).ok, false);
  assert.equal(parseWith(readApprovalDecision, { decision: "always" }).ok, false);
});

test("checkpoint events read their facts and reject unknown values", () => {
  const fixture = loadFixture("event-checkpoint-captured.json");
  assert.ok(isObject(fixture) && isObject(fixture["data"]));

  const event = readEvent(fixture);
  assert.equal(event.type, "checkpoint.captured");
  assert.equal(event.type === "checkpoint.captured" ? event.data.reason : null, "too_big");
  assert.equal(
    parseWith(readEvent, { ...fixture, data: { ...fixture["data"], status: "gone" } }).ok,
    false,
  );
  assert.equal(
    parseWith(readEvent, { ...fixture, data: { ...fixture["data"], reason: "slow" } }).ok,
    false,
  );
});
