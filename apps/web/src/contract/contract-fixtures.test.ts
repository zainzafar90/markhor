import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { readApprovalDecision, readApprovalReply } from "./run/approval-contract.ts";
import { readBlock, readBlockPage } from "./run/block-contract.ts";
import { readSubmitCommand } from "./run/command-contract.ts";
import { KIT_READERS, OPTIONAL_FIELDS } from "./contract-fixture-kit.ts";
import { GROWN_OPTIONAL } from "./contract-fixture-optional.ts";
import { mutations } from "./contract-fixture-mutations.ts";
import { isRecord, parseWith } from "./contract-reader.ts";
import {
  readConversationList,
  readCreateConversation,
} from "./conversation/conversation-contract.ts";
import { readConversationCreatedReply } from "./conversation/conversation-created-contract.ts";
import {
  readConversationRenamedReply,
  readRenameConversation,
} from "./conversation/conversation-rename-contract.ts";
import { readEvent } from "./run/event-contract.ts";
import { readResyncRequired } from "./conversation/resync-contract.ts";
import { readFingerprintVector } from "./run/fingerprint-contract.ts";
import {
  readAcceptedReply,
  readErrorReply,
  readAbandonReply,
  readOkReply,
  readSendAgainReply,
  readResolveCommand,
} from "./conversation/reply-contract.ts";
import { readEnvironmentInfo } from "./workspace/environment-info-contract.ts";
import { readQuestionAnswerBody, readQuestionReply } from "./run/question-contract.ts";
import { readSearchResults } from "./conversation/search-contract.ts";
import { TRANSFER_SERVER_ONLY } from "./transfer/transfer-fixture-kit.ts";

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
  "block-run-status-account.json": (value) => readBlock(value, "block"),
  "command-resolve.json": readResolveCommand,
  "command-submit-interrupt.json": readSubmitCommand,
  "command-submit-queue-next.json": readSubmitCommand,
  "conversation-create.json": readCreateConversation,
  "conversation-create-with-harness.json": readCreateConversation,
  "conversation-created-reply.json": readConversationCreatedReply,
  "conversation-list.json": readConversationList,
  "conversation-list-outcome.json": readConversationList,
  "conversation-list-background.json": readConversationList,
  "conversation-list-cache.json": readConversationList,
  "conversation-list-open-pr.json": readConversationList,
  "conversation-list-wakeup.json": readConversationList,
  "conversation-rename.json": readRenameConversation,
  "conversation-renamed-reply.json": readConversationRenamedReply,
  "environment.json": readEnvironmentInfo,
  "reply-accepted.json": readAcceptedReply,
  "reply-approval.json": readApprovalReply,
  "reply-replayed.json": readAcceptedReply,
  "reply-ok.json": readOkReply,
  "reply-abandon-abandoned.json": readAbandonReply,
  "reply-abandon-exists.json": readAbandonReply,
  "reply-send-again.json": readSendAgainReply,
  "stream-resync-required.json": readResyncRequired,
  "search-results.json": readSearchResults,
  "steer-event-refused.json": readEvent,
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

const files = readdirSync(FIXTURE_DIR).filter(
  (file) => file.endsWith(".json") && !TRANSFER_SERVER_ONLY.includes(file),
);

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

  test(`fixture ${file} ignores unknown fields and rejects missing ones`, () => {
    const read = readerFor(file);
    assert.ok(read);

    for (const mutation of mutations(loadFixture(file), [
      ...(OPTIONAL_FIELDS[file] ?? []),
      ...(GROWN_OPTIONAL[file] ?? []),
    ])) {
      assert.equal(
        parseWith(read, mutation.value).ok,
        mutation.unknown,
        `${file}: ${mutation.label}`,
      );
    }
  });
}

test("create without harness reads as the server default", () => {
  const fixture = loadFixture("conversation-create-with-harness.json");
  assert.ok(isRecord(fixture));
  delete fixture["harness"];

  assert.equal(readCreateConversation(fixture).harness, null);
  assert.equal(readCreateConversation(loadFixture("conversation-create.json")).harness, null);
  assert.equal(parseWith(readCreateConversation, { ...fixture, harness: "gpt" }).ok, false);
});

test("environment needs at least one known harness", () => {
  const fixture = loadFixture("environment.json");
  assert.ok(isRecord(fixture));

  assert.deepEqual(readEnvironmentInfo(fixture).harnesses, ["claude", "codex", "pi", "cursor"]);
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
  assert.ok(isRecord(fixture) && isRecord(fixture["data"]));

  assert.deepEqual(sources, ["auto", "user"]);
  const agent = { ...fixture, data: { ...fixture["data"], source: "agent" } };
  assert.equal(parseWith(readEvent, agent).ok, false);
});

test("approval readers reject values outside the contract", () => {
  const fixture = loadFixture("event-run-approval-resolved.json");
  assert.ok(isRecord(fixture) && isRecord(fixture["data"]));

  const pending = { ...fixture, data: { ...fixture["data"], status: "pending" } };
  assert.equal(parseWith(readEvent, pending).ok, false);
  assert.equal(parseWith(readApprovalDecision, { decision: "always" }).ok, false);
});

test("a newer server's enum values read as unknown instead of breaking the list", () => {
  const fixture = loadFixture("conversation-list-outcome.json");
  assert.ok(isRecord(fixture) && Array.isArray(fixture["conversations"]));

  const chat = fixture["conversations"][0];
  assert.ok(isRecord(chat));

  const future = {
    ...chat,
    status: "snoozing",
    attention: "billing",
    pending_ask: { kind: "form", summary: "Fill in a form" },
  };
  const [read] = readConversationList({ ...fixture, conversations: [future] }).conversations;

  assert.equal(read?.status, "unknown");
  assert.equal(read?.attention, "unknown");
  assert.deepEqual(read?.pending_ask, { kind: "unknown", summary: "Fill in a form" });

  const wrongType = { ...fixture, conversations: [{ ...chat, status: 3 }] };

  assert.equal(parseWith(readConversationList, wrongType).ok, false);
});
