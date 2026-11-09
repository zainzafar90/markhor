import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatMove } from "../contract/transfer/transfer-link-contract.ts";
import { chatMoveNote, moveSendRefusal } from "./transfer-chat-state.ts";

const LINK: ChatMove = {
  transfer_id: "01920000-0000-7000-8000-00000000f001",
  direction: "to",
  stage: "moving",
  machine: "mac",
  other_conversation_id: null,
  branch_note: null,
};

function summaryWith(link: ChatMove | undefined): { chat_move?: ChatMove } {
  return link === undefined ? {} : { chat_move: link };
}

test("a chat with no link is an ordinary chat", () => {
  assert.equal(chatMoveNote(undefined), null);
  assert.equal(moveSendRefusal(summaryWith(undefined)), null);
  assert.equal(moveSendRefusal(null), null);
});

test("a chat moving away is locked and names the target", () => {
  assert.deepEqual(chatMoveNote(LINK), {
    kind: "moving",
    machine: "mac",
    transferId: LINK.transfer_id,
  });
  assert.equal(
    moveSendRefusal(summaryWith(LINK)),
    "Moving to mac. Sends wait until the move is done.",
  );
});

test("a chat that moved away is read-only and links forward", () => {
  const moved: ChatMove = { ...LINK, stage: "moved", other_conversation_id: "c2" };

  assert.deepEqual(chatMoveNote(moved), { kind: "moved-away", machine: "mac", otherId: "c2" });
  assert.equal(
    moveSendRefusal(summaryWith(moved)),
    "This chat moved to mac. Continue in the new chat.",
  );
});

test("a chat that arrived by a move only carries a note and can be used", () => {
  const arrived: ChatMove = { ...LINK, direction: "from", stage: "moved", machine: "vps" };

  assert.deepEqual(chatMoveNote(arrived), {
    kind: "moved-here",
    machine: "vps",
    branchNote: null,
  });
  assert.equal(moveSendRefusal(summaryWith(arrived)), null);
});

test("an arrived chat carries the note that its branch name was taken", () => {
  const arrived: ChatMove = {
    ...LINK,
    direction: "from",
    stage: "moved",
    branch_note: "The branch name was taken here",
  };

  assert.deepEqual(chatMoveNote(arrived), {
    kind: "moved-here",
    machine: "mac",
    branchNote: "The branch name was taken here",
  });
});
