import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { readSubmitCommand } from "./command-contract.ts";
import { commandFingerprint, readFingerprintVector } from "./fingerprint-contract.ts";
import { readAcceptedReply } from "../conversation/reply-contract.ts";

const FIXTURE_DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function loadFixture(file: string): unknown {
  return JSON.parse(readFileSync(new URL(file, FIXTURE_DIR), "utf8"));
}

const vectors = readdirSync(FIXTURE_DIR).filter((name) => name.startsWith("fingerprint-vector"));

for (const file of vectors) {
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
