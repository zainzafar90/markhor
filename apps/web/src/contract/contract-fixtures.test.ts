import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlockPage } from "./block-contract.ts";
import { readSubmitCommand } from "./command-contract.ts";
import { parseWith } from "./contract-reader.ts";
import {
  readConversationCreatedReply,
  readConversationList,
  readCreateConversation,
} from "./conversation-contract.ts";
import { readEvent, readResyncRequired } from "./event-contract.ts";
import { commandFingerprint, readFingerprintVector } from "./fingerprint-contract.ts";
import {
  readAcceptedReply,
  readEnvironmentInfo,
  readErrorReply,
  readOkReply,
  readResolveCommand,
} from "./reply-contract.ts";

const FIXTURE_DIR = new URL("../../../../crates/contract/fixtures/", import.meta.url);

const EXACT_READERS: Record<string, (value: unknown) => unknown> = {
  "block-page.json": readBlockPage,
  "command-resolve.json": readResolveCommand,
  "command-submit-interrupt.json": readSubmitCommand,
  "command-submit-queue-next.json": readSubmitCommand,
  "conversation-create.json": readCreateConversation,
  "conversation-created-reply.json": readConversationCreatedReply,
  "conversation-list.json": readConversationList,
  "environment.json": readEnvironmentInfo,
  "reply-accepted.json": readAcceptedReply,
  "reply-replayed.json": readAcceptedReply,
  "reply-ok.json": readOkReply,
  "stream-resync-required.json": readResyncRequired,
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

function mutations(fixture: unknown): Array<{ label: string; value: unknown }> {
  const count = [...objectNodes(fixture)].length;
  const result: Array<{ label: string; value: unknown }> = [];

  for (let index = 0; index < count; index += 1) {
    const extra = structuredClone(fixture);
    const node = [...objectNodes(extra)][index];
    assert.ok(node);
    node["zz_unknown"] = 1;
    result.push({ label: `unknown field in node ${index}`, value: extra });

    for (const key of Object.keys(node).filter((name) => name !== "zz_unknown")) {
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
  assert.ok(files.length >= 29);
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

    for (const mutation of mutations(loadFixture(file))) {
      assert.equal(parseWith(read, mutation.value).ok, false, `${file}: ${mutation.label}`);
    }
  });
}

for (const file of files.filter((name) => name.startsWith("fingerprint-vector"))) {
  test(`fingerprint ${file} matches the server hash`, async () => {
    const vector = readFingerprintVector(loadFixture(file));

    assert.equal(await commandFingerprint(vector), vector.fingerprint);
  });
}

test("receipt fingerprint matches the queue-next command", async () => {
  const command = readSubmitCommand(loadFixture("command-submit-queue-next.json"));
  const reply = readAcceptedReply(loadFixture("reply-accepted.json"));
  const fingerprint = await commandFingerprint({
    conversation_id: reply.receipt.conversation_id,
    kind: command.kind,
    text: command.text,
    model: command.settings.model,
    expected_run_id: command.expected_run_id,
  });

  assert.equal(fingerprint, reply.receipt.fingerprint);
});
