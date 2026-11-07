import assert from "node:assert/strict";
import { test } from "node:test";

import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import { ageLabel, barFacts, headerShip, prChip, shipActions } from "./ship-actions.ts";

const CONTEXT = { envLabel: "vps", online: true };
const HEAD = "a".repeat(40);

function status(patch: Partial<GitStatusReply> = {}): GitStatusReply {
  return {
    environment_id: "e",
    conversation_id: "c",
    folder: "/f",
    branch: "markhor/ab12",
    base_branch: "main",
    default_branch: "main",
    detached: false,
    no_commits: false,
    remote: "origin",
    upstream: null,
    ahead: null,
    behind: null,
    uncommitted: 0,
    unpushed: 0,
    files: [],
    files_truncated: false,
    pr: null,
    pr_unavailable: null,
    fetch: "not_run",
    ...patch,
  };
}

function reasons(patch: Partial<GitStatusReply>, context = CONTEXT): Record<string, string | null> {
  return Object.fromEntries(shipActions(status(patch), context).map((a) => [a.id, a.reason]));
}

test("a clean branch with nothing to push offers only reasons", () => {
  const clean = reasons({ upstream: "origin/markhor/ab12", ahead: 0, behind: 0 });

  assert.equal(clean["commit"], "Nothing to commit.");
  assert.equal(clean["push"], "Nothing to push.");
  assert.equal(clean["pr"], null);
});

test("dirty files enable commit; an unpushed branch enables push and holds the PR", () => {
  const dirty = reasons({ uncommitted: 2, unpushed: 1 });

  assert.equal(dirty["commit"], null);
  assert.equal(dirty["push"], null);
  assert.equal(dirty["pr"], "Push the branch first.");
  assert.equal(dirty["publish"], null);
});

test("behind the upstream disables push and says to pull or rebase", () => {
  const behind = reasons({ upstream: "origin/x", behind: 2, unpushed: 1 });

  assert.equal(behind["push"], "Behind origin/x: pull or rebase first.");
});

test("an open PR swaps Open PR for Merge PR; a draft disables the merge", () => {
  const open = status({
    pr: { number: 3, url: "u", state: "open", checks: "passing", head: HEAD },
  });
  const draft = status({ pr: { number: 3, url: "u", state: "draft", checks: null, head: HEAD } });
  const ids = (s: GitStatusReply) => shipActions(s, CONTEXT).map((a) => a.id);

  assert.deepEqual(ids(open), ["commit", "push", "merge", "publish"]);
  assert.equal(
    shipActions(draft, CONTEXT).find((a) => a.id === "merge")?.reason,
    "The pull request is a draft.",
  );
  assert.ok(shipActions(open, CONTEXT).find((a) => a.id === "merge")?.reason === null);
});

test("merge stays off until a refresh has read the head the user would merge", () => {
  const unread = status({ pr: { number: 3, url: "u", state: null, checks: null, head: null } });
  const merge = shipActions(unread, CONTEXT).find((a) => a.id === "merge");

  assert.equal(merge?.reason, "The pull request has not been read from GitHub yet.");
});

test("a merged or closed PR is not mergeable again; closed allows a new one", () => {
  const merged = status({ pr: { number: 3, url: "u", state: "merged", checks: null, head: HEAD } });
  const closed = status({ pr: { number: 3, url: "u", state: "closed", checks: null, head: HEAD } });

  assert.ok(!shipActions(merged, CONTEXT).some((a) => a.id === "merge" || a.id === "pr"));
  assert.ok(shipActions(closed, CONTEXT).some((a) => a.id === "pr"));
});

test("no remote keeps Publish to GitHub and hides push and PR", () => {
  const ids = shipActions(status({ remote: null, uncommitted: 1 }), CONTEXT);

  assert.deepEqual(
    ids.map((a) => [a.id, a.label]),
    [
      ["commit", "Commit"],
      ["publish", "Publish to GitHub"],
    ],
  );
});

test("a detached head disables every write with the same reason", () => {
  const detached = reasons({ detached: true, branch: null, uncommitted: 1 });

  for (const id of ["commit", "push", "pr", "publish"]) {
    assert.equal(detached[id], "HEAD is detached; switch to a branch first.", id);
  }
});

test("offline disables everything and names the machine", () => {
  const off = reasons({ uncommitted: 1 }, { envLabel: "vps", online: false });

  for (const reason of Object.values(off)) {
    assert.equal(reason, "vps is offline.");
  }
});

test("gh problems name the machine on the PR button", () => {
  assert.equal(
    reasons({ upstream: "o/x", pr_unavailable: "gh_logged_out" })["pr"],
    "gh is not signed in on vps.",
  );
});

test("bar facts list only what is true, and flag being behind", () => {
  const facts = barFacts(
    status({ uncommitted: 3, unpushed: 2, upstream: "o/x", ahead: 2, behind: 1 }),
  );

  assert.deepEqual(
    facts.map((f) => f.text),
    ["3 uncommitted", "2 unpushed", "↑2 ↓1"],
  );
  assert.equal(facts[2]?.tone, "warn");
  assert.deepEqual(
    barFacts(status({ detached: true, no_commits: true })).map((f) => f.key),
    ["detached", "no-commits"],
  );
});

test("the PR chip joins number, state and non-empty checks", () => {
  const chip = prChip(
    status({ pr: { number: 12, url: "u", state: "open", checks: "failing", head: HEAD } }),
  );

  assert.deepEqual(chip, { text: "PR #12 · open · checks failing", tone: "warn" });
  assert.equal(prChip(status()), null);
  assert.equal(
    prChip(status({ pr: { number: 1, url: "u", state: null, checks: "none", head: null } }))?.text,
    "PR #1",
  );
});

test("the header shows Commit for changes and Push for commits, else nothing", () => {
  assert.deepEqual(headerShip(status()), { commit: false, push: false });
  assert.deepEqual(headerShip(status({ uncommitted: 2 })), { commit: true, push: false });
  assert.deepEqual(headerShip(status({ unpushed: 1 })), { commit: false, push: true });
  assert.deepEqual(headerShip(status({ ahead: 2 })), { commit: false, push: true });
  assert.deepEqual(headerShip(status({ remote: null, ahead: 2 })), { commit: false, push: false });
});

test("age reads just now, minutes, then hours", () => {
  assert.equal(ageLabel(0, 10_000), "just now");
  assert.equal(ageLabel(0, 180_000), "3 min ago");
  assert.equal(ageLabel(0, 3 * 3_600_000), "3 h ago");
});

test("a remote that is not GitHub says why there is no PR", () => {
  assert.equal(
    reasons({ upstream: "o/x", pr_unavailable: "not_github" })["pr"],
    "Pull requests need a GitHub remote.",
  );
});
