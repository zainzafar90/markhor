import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readConversationList } from "../conversation/conversation-contract.ts";
import { readEvent } from "../run/event-contract.ts";
import { readImportCandidates } from "./session-import-contract.ts";
import { readStartTransferRequest, readTransferView } from "./transfer-contract.ts";
import { readTransferPreview } from "./transfer-preview-contract.ts";
import { TRANSFER_SERVER_ONLY } from "./transfer-fixture-kit.ts";
import { readChatMove } from "./transfer-link-contract.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): Record<string, unknown> {
  const value: unknown = JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));

  assert.ok(typeof value === "object" && value !== null && !Array.isArray(value));

  return Object.fromEntries(Object.entries(value));
}

test("a chat in the list can carry its move link", () => {
  const list = fixture("conversation-list.json");
  const [first] = readConversationList(list).conversations;
  const link = fixture("transfer-chat-move.json");
  const chats = list["conversations"];

  assert.ok(first && Array.isArray(chats));
  assert.equal(first.chat_move, undefined);

  const withLink = { ...list, conversations: [{ ...chats[0], chat_move: link }] };

  assert.equal(readConversationList(withLink).conversations[0]?.chat_move?.stage, "moved");
});

test("a move link rejects a direction or stage the contract does not have", () => {
  const link = fixture("transfer-chat-move.json");

  assert.equal(
    parseWith((v) => readChatMove(v, "link"), { ...link, direction: "sideways" }).ok,
    false,
  );
  assert.equal(parseWith((v) => readChatMove(v, "link"), { ...link, stage: "done" }).ok, false);
  assert.equal(
    parseWith((v) => readChatMove(v, "link"), { ...link, other_conversation_id: null }).ok,
    true,
  );
});

test("a move link reads the branch note and an old link has none", () => {
  const link = fixture("transfer-chat-move.json");
  const noted = parseWith((v) => readChatMove(v, "link"), { ...link, branch_note: "taken" });
  const old = parseWith((v) => readChatMove(v, "link"), link);

  assert.equal(noted.ok && noted.value.branch_note, "taken");
  assert.equal(old.ok && old.value.branch_note, null);
});

test("a preview rejects a refusal reason, folder state or machine kind it does not know", () => {
  const preview = fixture("reply-transfer-preview-refused.json");
  const refusals = [{ reason: "tired", message: "x" }];

  assert.equal(parseWith(readTransferPreview, { ...preview, refusals }).ok, false);
  assert.equal(parseWith(readTransferPreview, { ...preview, folder: { state: "lost" } }).ok, false);
  assert.equal(
    parseWith(readTransferView, {
      ...fixture("reply-transfer-view.json"),
      source: { kind: "cloud" },
    }).ok,
    false,
  );
});

test("a move view rejects a state outside the contract", () => {
  const view = fixture("reply-transfer-view.json");

  assert.equal(parseWith(readTransferView, { ...view, state: "paused" }).ok, false);
  assert.equal(parseWith(readTransferView, { ...view, state: "committed", reason: null }).ok, true);
});

test("a move request, view and preview carry the target account", () => {
  const start = readStartTransferRequest(fixture("transfer-start-request-account.json"));
  const view = readTransferView(fixture("reply-transfer-view-account.json"));
  const preview = readTransferPreview(fixture("reply-transfer-preview-accounts.json"));

  assert.equal(start.target_account, "01920000-0000-7000-8000-00000000ac01");
  assert.equal(view.target_account, "01920000-0000-7000-8000-00000000ac01");
  assert.equal(preview.target_accounts[0]?.label, "Work");
});

test("a move without an account reads as the Default one", () => {
  const start = readStartTransferRequest(fixture("transfer-start-request.json"));
  const view = readTransferView(fixture("reply-transfer-view.json"));
  const preview = readTransferPreview(fixture("reply-transfer-preview.json"));

  assert.equal(start.target_account, undefined);
  assert.equal(view.target_account, undefined);
  assert.deepEqual(preview.target_accounts, []);
});

test("the moved events carry their data through the event reader", () => {
  const movedIn = readEvent(fixture("event-conversation-moved-in.json"));
  const movedOut = readEvent(fixture("event-conversation-moved-out.json"));

  assert.ok(movedIn.type === "conversation.moved_in");
  assert.equal(movedIn.data.pending.kind, "moved");
  assert.equal(movedIn.data.pending.moved_from, "vps");
  assert.ok(movedOut.type === "conversation.moved_out");
  assert.equal(movedOut.data.target_name, "mac");
});

test("every fixture the web leaves to the server exists, so the list cannot go stale", () => {
  for (const file of TRANSFER_SERVER_ONLY) {
    assert.ok(existsSync(new URL(file, FIXTURES)), `${file} is not a fixture`);
  }
});

function candidatesPayload(): { candidates: Record<string, unknown>[] } {
  const value = fixture("reply-import-candidates.json");
  const rows = value["candidates"];

  assert.ok(Array.isArray(rows));

  return { ...value, candidates: rows };
}

test("a candidate names the accounts whose folders hold its sessions", () => {
  const [first] = readImportCandidates(candidatesPayload()).candidates;

  assert.deepEqual(first?.accounts, ["Default", "Work"]);
});

test("a candidate from an older server has no account names", () => {
  const old = candidatesPayload();

  for (const row of old.candidates) {
    delete row["accounts"];
  }

  assert.deepEqual(readImportCandidates(old).candidates[0]?.accounts, []);
});
