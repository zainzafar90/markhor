import assert from "node:assert/strict";
import { test } from "node:test";

import { registerUpdater } from "../composer/composer-insert.ts";
import {
  deliverSpeech,
  mayRefocus,
  type DraftTarget,
  type TakeContext,
} from "./dictation-deliver.ts";
import { ADDED_AT_END, notSavedNotice } from "./dictation-notice.ts";
import { dismissRecovered, recoveredFor } from "./recovery/dictation-recovery.ts";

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

function savedDrafts(initial: Record<string, string>, full = false): Map<string, string> {
  const data = new Map(Object.entries(initial));

  Object.assign(globalThis, {
    localStorage: {
      getItem: (key: string) => data.get(key) ?? null,
      setItem: (key: string, value: string) => {
        if (full) {
          throw new Error("quota");
        }

        data.set(key, value);
      },
      removeItem: (key: string) => void data.delete(key),
    },
  });

  return data;
}

test("speech with a closed composer lands in the saved draft at the captured spot", () => {
  const drafts = savedDrafts({ "markhor.draft:chat-a": "fix bug" });
  const note = deliverSpeech({ text: "the", context: context("fix bug", 3) }, null);

  assert.equal(note, null);
  assert.equal(drafts.get("markhor.draft:chat-a"), "fix the bug");
});

test("a saved draft that moved on gets the speech at the end", () => {
  const drafts = savedDrafts({ "markhor.draft:chat-a": "fix bug now" });

  deliverSpeech({ text: "please", context: context("fix bug", 3) }, null);

  assert.equal(drafts.get("markhor.draft:chat-a"), "fix bug now please");
});

test("speech for a chat the composer has left goes to that chat's draft", () => {
  const got: string[] = [];
  const stop = registerUpdater("chat-a", (change) => got.push(change("old")));
  const other: DraftTarget = { ...target("elsewhere"), conversationId: "chat-b" };
  const note = deliverSpeech({ text: "for chat a", context: context("old", 3) }, other);

  stop();

  assert.equal(note, null);
  assert.deepEqual(got, ["old for chat a"]);
});

test("speech that cannot be saved is handed back in a notice, never dropped", () => {
  savedDrafts({}, true);

  const note = deliverSpeech({ text: " keep me ", context: context("", 0) }, null);

  assert.deepEqual(note, notSavedNotice("keep me"));
  dismissRecovered("chat-a");
});

test("words that cannot be saved wait for their chat's composer", () => {
  savedDrafts({}, true);
  deliverSpeech({ text: "keep me", context: context("", 0) }, null);

  assert.deepEqual(recoveredFor("chat-a"), [notSavedNotice("keep me")]);
  dismissRecovered("chat-a");
});

test("focus returns only when nothing else holds it", () => {
  const input = new EventTarget();
  const body = new EventTarget();

  assert.equal(mayRefocus(null, input, body), true);
  assert.equal(mayRefocus(body, input, body), true);
  assert.equal(mayRefocus(input, input, body), true);
  assert.equal(mayRefocus(new EventTarget(), input, body), false);
});

test("a result of only spaces changes nothing", () => {
  const box = target("keep this");
  const note = deliverSpeech({ text: "   ", context: context("keep this", 4) }, box);

  assert.equal(note, null);
  assert.deepEqual(box.writes, []);
});
