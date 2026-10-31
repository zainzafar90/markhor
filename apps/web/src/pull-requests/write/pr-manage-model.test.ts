import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrCheck } from "../../contract/git/pull-request-checks-contract.ts";
import {
  editChanges,
  editConflict,
  editProblem,
  manageActions,
  mergeBlock,
  rerunnableFailing,
  staleMergeCode,
} from "./pr-manage-model.ts";

function check(state: PrCheck["state"], rerunnable: boolean): PrCheck {
  return {
    name: "c",
    state,
    required: null,
    duration_ms: null,
    details_url: null,
    rerunnable,
  };
}

test("an open PR offers draft and close, a draft offers ready and close", () => {
  assert.deepEqual(manageActions("open"), ["draft", "close"]);
  assert.deepEqual(manageActions("draft"), ["ready", "close"]);
});

test("a closed PR can only be reopened and a merged one has nothing to change", () => {
  assert.deepEqual(manageActions("closed"), ["reopen"]);
  assert.deepEqual(manageActions("merged"), []);
});

test("an unchanged title and body send nothing, so null leaves them as they are", () => {
  const header = { title: "T", body: "B", body_cut: false };

  assert.deepEqual(editChanges(header, "T", "B"), { title: null, body: null });
});

test("only the field that changed is sent", () => {
  const header = { title: "T", body: "B", body_cut: false };

  assert.deepEqual(editChanges(header, "T2", "B"), { title: "T2", body: null });
  assert.deepEqual(editChanges(header, "T", ""), { title: null, body: "" });
});

test("a blank title is refused before any write", () => {
  assert.equal(editProblem("   "), "The title can't be empty.");
  assert.equal(editProblem("ok"), null);
});

test("only failing checks that GitHub Actions can re-run count", () => {
  const checks = [
    check("failing", true),
    check("failing", false),
    check("passing", true),
    check("pending", true),
  ];

  assert.equal(rerunnableFailing(checks), 1);
  assert.equal(rerunnableFailing([check("failing", false)]), 0);
});

test("merge is blocked for a draft, a closed PR, a PR of another chat and offline", () => {
  const base = {
    state: "open",
    online: true,
    envLabel: "Mac",
    chatPrNumber: 7,
    number: 7,
  } as const;

  assert.equal(mergeBlock(base), null);
  assert.match(mergeBlock({ ...base, state: "draft" }) ?? "", /draft/);
  assert.match(mergeBlock({ ...base, state: "closed" }) ?? "", /open/);
  assert.match(mergeBlock({ ...base, chatPrNumber: 9 }) ?? "", /chat that owns/);
  assert.match(mergeBlock({ ...base, online: false }) ?? "", /offline/);
});

test("a moved head or a different PR means the user must look again", () => {
  assert.equal(staleMergeCode("pr_head_moved"), true);
  assert.equal(staleMergeCode("pr_not_found"), true);
  assert.equal(staleMergeCode("git_failed"), false);
  assert.equal(staleMergeCode(null), false);
});

test("a cut description is never sent back, so its omitted tail survives", () => {
  const header = { title: "T", body: "B", body_cut: true };

  assert.deepEqual(editChanges(header, "T2", "B plus more"), { title: "T2", body: null });
});

test("a title-only edit leaves a description another device changed alone", () => {
  const opened = { title: "T", body: "old", body_cut: false };

  assert.deepEqual(editChanges(opened, "T2", "old"), { title: "T2", body: null });
});

test("editing a field another device changed since opening is refused", () => {
  const opened = { title: "T", body: "old", body_cut: false };
  const latest = { title: "T", body: "new", body_cut: false };

  assert.match(editConflict(opened, latest, { title: null, body: "mine" }) ?? "", /description/);
  assert.match(
    editConflict(opened, { ...latest, title: "X" }, { title: "Y", body: null }) ?? "",
    /title/,
  );
  assert.equal(editConflict(opened, latest, { title: "T2", body: null }), null);
});
