import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readChatGroupReply } from "./chat-group-contract.ts";
import { readCreateChatGroup } from "./chat-group-request-contract.ts";
import { parseWith } from "../contract-reader.ts";
import { readErrorReply } from "./reply-contract.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function record(value: unknown): Record<string, unknown> {
  assert.ok(typeof value === "object" && value !== null && !Array.isArray(value));

  return { ...value };
}

function fixture(name: string): Record<string, unknown> {
  return record(JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8")));
}

function firstOf(value: unknown): Record<string, unknown> {
  assert.ok(Array.isArray(value));

  return record(value[0]);
}

test("a create without attachments reads as none, so a plain send stays valid", () => {
  const body = readCreateChatGroup(fixture("chat-group-create-minimal.json"));

  assert.equal(body.attachments, undefined);
  assert.equal(body.images_as_files, undefined);
  assert.equal(body.project_id, null);
});

test("a create with an unknown placement is refused, since the server has two", () => {
  const body = { ...fixture("chat-group-create.json"), placement: "sandbox" };

  assert.equal(parseWith(readCreateChatGroup, body).ok, false);
});

test("a target with a permission mode the contract lacks is refused", () => {
  const body = fixture("chat-group-create.json");
  const targets = [{ ...firstOf(body["targets"]), permission_mode: "root" }];

  assert.equal(parseWith(readCreateChatGroup, { ...body, targets }).ok, false);
});

test("a member state other than started or failed is refused, not shown as started", () => {
  const reply = fixture("reply-chat-group.json");
  const group = record(reply["group"]);
  const members = [{ ...firstOf(group["members"]), state: "pending" }];

  assert.equal(parseWith(readChatGroupReply, { ...reply, group: { ...group, members } }).ok, false);
});

test("a failed member keeps its failure text for the Retry line", () => {
  const reply = readChatGroupReply(fixture("reply-chat-group.json"));
  const failed = reply.group.members.find((member) => member.state === "failed");

  assert.equal(failed?.failure, "Codex is not enabled on this server.");
});

test("group_id_conflict reads as a known error code, so its copy can show", () => {
  const parsed = parseWith(readErrorReply, fixture("reply-error-group-id-conflict.json"));

  assert.ok(parsed.ok);
  assert.equal(parsed.value.error, "group_id_conflict");
});
