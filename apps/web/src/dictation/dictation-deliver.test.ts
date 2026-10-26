import assert from "node:assert/strict";
import { test } from "node:test";

import { registerInserter } from "../composer/composer-insert.ts";
import { deliverSpeech, type DraftTarget, type TakeContext } from "./dictation-deliver.ts";
import { ADDED_AT_END } from "./dictation-notice.ts";

function target(draft: string): DraftTarget & { writes: [string, number][]; focused: number } {
  const writes: [string, number][] = [];
  const state = { draft, focused: 0 };

  return {
    conversationId: "chat-a",
    read: () => state.draft,
    set(text, caret) {
      state.draft = text;
      writes.push([text, caret]);
    },
    focus: () => void (state.focused += 1),
    writes,
    get focused() {
      return state.focused;
    },
  };
}

const context = (draft: string, start: number): TakeContext => ({
  conversationId: "chat-a",
  anchor: { draft, start, end: start },
});

test("speech goes in at the caret and the box keeps focus", () => {
  const box = target("fix bug");
  const note = deliverSpeech({ text: "the", context: context("fix bug", 3) }, box);

  assert.equal(note, null);
  assert.deepEqual(box.writes, [["fix the bug", 7]]);
  assert.equal(box.focused, 1);
});

test("a draft that changed during the take gets the speech at the end with a note", () => {
  const box = target("fix bug now");
  const note = deliverSpeech({ text: "please", context: context("fix bug", 3) }, box);

  assert.deepEqual(note, ADDED_AT_END);
  assert.deepEqual(box.writes, [["fix bug now please", 18]]);
});

test("speech with a closed composer lands in the saved draft instead of being lost", () => {
  const got: string[] = [];
  const stop = registerInserter("chat-a", (snippet) => got.push(snippet));
  const note = deliverSpeech({ text: "still here", context: context("old", 3) }, null);

  stop();

  assert.equal(note, null);
  assert.deepEqual(got, ["still here"]);
});

test("speech for a chat the composer has left goes to that chat's draft", () => {
  const got: string[] = [];
  const stop = registerInserter("chat-a", (snippet) => got.push(snippet));
  const other: DraftTarget = { ...target("elsewhere"), conversationId: "chat-b" };
  const note = deliverSpeech({ text: "for chat a", context: context("old", 3) }, other);

  stop();

  assert.equal(note, null);
  assert.deepEqual(got, ["for chat a"]);
});

test("a result of only spaces changes nothing", () => {
  const box = target("keep this");
  const note = deliverSpeech({ text: "   ", context: context("keep this", 4) }, box);

  assert.equal(note, null);
  assert.deepEqual(box.writes, []);
});
