import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlock } from "../run/block-contract.ts";
import { readSubmitCommand } from "../run/command-contract.ts";
import { parseWith } from "../contract-reader.ts";
import { readEvent } from "../run/event-contract.ts";
import { commandFingerprint } from "../run/fingerprint-contract.ts";
import { readEnvironmentInfo } from "./environment-info-contract.ts";

const FIXTURE_DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function loadFixture(file: string): Record<string, unknown> {
  return JSON.parse(readFileSync(new URL(file, FIXTURE_DIR), "utf8"));
}

test("an older server without steer_harnesses reads as no agent can steer", () => {
  const { steer_harnesses: _dropped, ...older } = loadFixture("environment.json");

  assert.deepEqual(readEnvironmentInfo(older).steer_harnesses, []);
  assert.deepEqual(readEnvironmentInfo(loadFixture("environment.json")).steer_harnesses, [
    "claude",
    "codex",
    "pi",
  ]);
});

test("a text-only command keeps its v1 fingerprint when attachment fields are empty", async () => {
  const base = {
    conversation_id: "01920000-0000-7000-8000-00000000c001",
    kind: "queue_next" as const,
    text: "hi",
    model: null,
    expected_run_id: null,
  };

  assert.equal(
    await commandFingerprint({ ...base, attachments: [], images_as_files: false }),
    await commandFingerprint(base),
  );
  assert.notEqual(
    await commandFingerprint({ ...base, images_as_files: true }),
    await commandFingerprint(base),
  );
});

test("a different attachment list is a different command, not a replay", async () => {
  const base = {
    conversation_id: "01920000-0000-7000-8000-00000000c001",
    kind: "queue_next" as const,
    text: "",
    model: null,
    expected_run_id: null,
  };
  const one = await commandFingerprint({
    ...base,
    attachments: ["01920000-0000-7000-8000-0000000a7001"],
  });
  const two = await commandFingerprint({
    ...base,
    attachments: ["01920000-0000-7000-8000-0000000a7002"],
  });

  assert.notEqual(one, two);
});

test("attachment ids must be uuids and a steer reads its run binding", () => {
  const fixture = loadFixture("command-submit-attachments.json");
  const steer = readSubmitCommand(loadFixture("command-submit-steer.json"));

  assert.equal(parseWith(readSubmitCommand, { ...fixture, attachments: ["x"] }).ok, false);
  assert.equal(steer.kind, "steer");
  assert.equal(steer.expected_run_id, "01920000-0000-7000-8000-00000000f001");
  assert.equal(steer.attachments, undefined);
});

test("steer statuses, requeue and delivery events read through the strict readers", () => {
  const block = readBlock(loadFixture("block-user-steering.json"), "block");
  const delivered = readEvent(loadFixture("event-run-steer-delivered.json"));
  const requeued = readEvent(loadFixture("event-command-requeued.json"));

  assert.ok(block.kind === "user_text" && block.status === "steering");
  assert.equal(delivered.type, "run.steer_delivered");
  assert.ok(requeued.type === "command.requeued" && requeued.data.queue_position === 0);
});

test("a user block keeps its attachment refs, image and file", () => {
  const block = readBlock(loadFixture("block-user-attachments.json"), "block");

  assert.ok(block.kind === "user_text");
  assert.deepEqual(
    block.attachments?.map((item) => [item.kind, item.name, item.thumbnail]),
    [
      ["image", "screenshot.png", true],
      ["file", "notes.txt", false],
    ],
  );
});
