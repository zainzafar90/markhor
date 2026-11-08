import assert from "node:assert/strict";
import { test } from "node:test";

import { foldComments, type ReplyComment } from "../reply-comments/reply-comment-format.ts";
import {
  planRestore,
  reconcileDrafts,
  restoreEarlierSteer,
  type RestoreIo,
} from "./steer-restore.ts";

const NOTE: ReplyComment = { id: "c1", quote: "a line", comment: "fix this", source: null };

function io(persisted: string, tray: readonly ReplyComment[] = [], visible = persisted) {
  const state = { persisted, tray, shown: null as string | null, cleared: false };
  const fake: RestoreIo = {
    visible: () => visible,
    readPersisted: () => state.persisted,
    swapPersisted: (expected, text) => {
      if (state.persisted !== expected) {
        return false;
      }

      state.persisted = text;

      return true;
    },
    tray: () => state.tray,
    removeComments: (ids) => {
      state.cleared = ids.length > 0;
    },
    show: (text) => {
      state.shown = text;
    },
  };

  return { state, fake };
}

test("an empty box gets the earlier steer", () => {
  assert.deepEqual(planRestore("", [], "first"), { draft: "first", carried: [] });
});

test("newer text stays below the earlier steer", () => {
  assert.equal(planRestore("second", [], "first")?.draft, "first\n\nsecond");
});

test("a box that already holds the steer needs nothing", () => {
  assert.equal(planRestore("first", [], "first"), null);
  assert.equal(planRestore("a first b", [], "first"), null);

  const sent = foldComments("body", [NOTE]);

  assert.equal(planRestore("body", [NOTE], sent), null);
});

test("comments already inside the steer leave the tray, so they are not folded twice", () => {
  const sent = foldComments("body", [NOTE]);
  const plan = planRestore("other", [NOTE], sent);

  assert.deepEqual(plan, { draft: `${sent}\n\nother`, carried: ["c1"] });
});

test("a tray the steer did not carry stays", () => {
  assert.deepEqual(planRestore("", [NOTE], "plain steer")?.carried, []);
});

test("restore builds on the latest saved draft, not the one in this tab", () => {
  const { state, fake } = io("newer edits from the second tab");

  assert.equal(restoreEarlierSteer(fake, "earlier"), true);
  assert.equal(state.persisted, "earlier\n\nnewer edits from the second tab");
  assert.equal(state.shown, state.persisted);
});

test("restore reports false and writes nothing when the box holds the steer", () => {
  const { state, fake } = io("same");

  assert.equal(restoreEarlierSteer(fake, "same"), false);
  assert.equal(state.shown, null);
});

test("restore clears the tray only after the draft is saved", () => {
  const sent = foldComments("body", [NOTE]);
  const { state, fake } = io("other", [NOTE]);

  restoreEarlierSteer(fake, sent);

  assert.equal(state.cleared, true);
});

test("a draft that did not stick is an error, and the tray stays", () => {
  const { state, fake } = io("other", [NOTE]);

  fake.swapPersisted = () => true;

  assert.throws(() => restoreEarlierSteer(fake, foldComments("body", [NOTE])), /not saved/);
  assert.equal(state.cleared, false);
  assert.equal(state.shown, null);
});

test("a storage error propagates so the saved steer is kept", () => {
  const { fake } = io("other");

  fake.swapPersisted = () => {
    throw new Error("quota exceeded");
  };

  assert.throws(() => restoreEarlierSteer(fake, "earlier"), /quota/);
});

test("unsaved text on screen is never replaced by another tab's saved draft", () => {
  const { state, fake } = io("saved by tab two", [], "typed here, write failed");

  restoreEarlierSteer(fake, "earlier");

  assert.ok(state.persisted.startsWith("earlier\n\n"));
  assert.ok(state.persisted.includes("typed here, write failed"));
  assert.ok(state.persisted.includes("saved by tab two"));
  assert.equal(state.shown, state.persisted);
});

test("a draft another tab saves mid-restore is kept, not overwritten", () => {
  const { state, fake } = io("first save", [], "");
  const swap = fake.swapPersisted;
  let raced = false;

  fake.swapPersisted = (expected, text) => {
    if (!raced) {
      raced = true;
      state.persisted = "tab two save";
    }

    return swap(expected, text);
  };

  assert.equal(restoreEarlierSteer(fake, "earlier"), true);
  assert.equal(state.persisted, "earlier\n\ntab two save");
});

test("a draft that never settles is an error, and the tray stays", () => {
  const { state, fake } = io("busy", [NOTE]);
  let tick = 0;

  fake.readPersisted = () => `tab two save ${(tick += 1)}`;
  fake.swapPersisted = () => false;

  assert.throws(() => restoreEarlierSteer(fake, foldComments("body", [NOTE])), /kept changing/);
  assert.equal(state.cleared, false);
});

test("reconciling keeps both drafts unless one holds the other", () => {
  assert.equal(reconcileDrafts("same", "same"), "same");
  assert.equal(reconcileDrafts("", "saved"), "saved");
  assert.equal(reconcileDrafts("typed", ""), "typed");
  assert.equal(reconcileDrafts("abc", "ab"), "abc");
  assert.equal(reconcileDrafts("ab", "abc"), "abc");
  assert.equal(reconcileDrafts("typed", "saved"), "saved\n\ntyped");
});
