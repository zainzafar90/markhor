import assert from "node:assert/strict";
import { test } from "node:test";

import type { GitStatusReply, PrSummary } from "../contract/git/git-status-contract.ts";
import { changesMenuItems } from "./changes-menu-items.ts";
import type { ShipStep } from "./next-ship-step.ts";

const PR: PrSummary = { number: 7, url: "u", state: "open", checks: null, head: null };

function items(pr: PrSummary | null, step: ShipStep | null): string[] {
  const status: GitStatusReply = {
    environment_id: "e",
    conversation_id: "c",
    folder: "/f",
    branch: "w",
    base_branch: "main",
    default_branch: "main",
    detached: false,
    no_commits: false,
    remote: "origin",
    upstream: "origin/w",
    ahead: 0,
    behind: 0,
    uncommitted: 2,
    unpushed: 0,
    files: [],
    files_truncated: false,
    pr,
    pr_unavailable: null,
    fetch: "done",
  };

  return changesMenuItems({
    status,
    envLabel: "mac",
    online: true,
    busy: false,
    canSwitch: false,
    step,
    press: () => undefined,
    openPr: () => undefined,
    openTray: () => undefined,
  }).map((item) => item.label);
}

test("an open PR stays reachable when the pill is another step", () => {
  assert.equal(items(PR, { kind: "commit" })[0], "View PR #7");
});

test("no View PR item when the pill already opens it or there is none", () => {
  assert.ok(!items(PR, { kind: "open_pr", number: 7 }).includes("View PR #7"));
  assert.ok(!items(null, { kind: "commit" }).some((label) => label.startsWith("View PR")));
});
