import assert from "node:assert/strict";
import { test } from "node:test";

import type {
  RefusalReason,
  TransferPreview,
} from "../contract/transfer/transfer-preview-contract.ts";
import { readyPreview, refusedPreview } from "./transfer-test-kit.ts";
import {
  agentLine,
  branchLine,
  folderLine,
  movesLines,
  staysLines,
  withMachineLabels,
} from "./transfer-plan-text.ts";
import { needsAction, previewButton, refusalAction, whyIsRepeated } from "./transfer-rules.ts";

function refusing(reason: RefusalReason, message: string): TransferPreview {
  return { ...readyPreview(), refusals: [{ reason, message }] };
}

test("a preview with no refusals enables Move", () => {
  assert.deepEqual(previewButton(readyPreview()), { enabled: true });
});

test("every refusal reason blocks Move and says why", () => {
  const reasons: RefusalReason[] = [
    "same_machine",
    "run_active",
    "already_moving",
    "agent_off",
    "agent_signed_out",
    "agent_too_old",
    "agent_missing",
    "attachments_too_big",
    "chat_too_long",
    "patch_too_big",
    "no_remote",
    "detached_head",
    "project_missing",
    "branch_not_on_remote",
    "branch_not_pushed",
    "remote_unreachable",
  ];

  for (const reason of reasons) {
    const button = previewButton(refusing(reason, `because ${reason}`));

    assert.deepEqual(button, { enabled: false, reason: `because ${reason}` });
  }
});

test("several refusals show the first and count the rest", () => {
  assert.deepEqual(previewButton(refusedPreview()), {
    enabled: false,
    reason: "Add this repo on mac first (and 1 more)",
  });
});

test("only a missing repo and an unpushed branch can be fixed from the sheet", () => {
  assert.equal(refusalAction("project_missing"), "add-project");
  assert.equal(refusalAction("branch_not_pushed"), "push");
  assert.equal(refusalAction("branch_not_on_remote"), "push");
  assert.equal(refusalAction("run_active"), null);
  assert.equal(refusalAction("agent_signed_out"), null);
});

test("the sheet offers Add project or Push first only when a refusal asks for it", () => {
  assert.equal(needsAction(refusedPreview(), "add-project"), true);
  assert.equal(needsAction(refusedPreview(), "push"), false);
  assert.equal(needsAction(refusing("branch_not_pushed", "x"), "push"), true);
  assert.equal(needsAction(readyPreview(), "push"), false);
});

test("the moves column lists history, settings, marks, attachments with size, and the queue", () => {
  const lines = movesLines(readyPreview());

  assert.deepEqual(lines, [
    "42 messages and replies in 6 turns",
    "Title, model (opus), effort, permission mode (Ask) and sub-agent setting",
    "1 bookmark, pins and snooze",
    "The to-do snapshot",
    "1 attachment, 2 KB in all",
    "1 queued message, paused on arrival",
  ]);
});

test("a Full access chat says so, and that nothing asks on the target", () => {
  const lines = movesLines({ ...readyPreview(), permission_mode: "full_access" });

  assert.equal(
    lines[1],
    "Title, model (opus), effort, permission mode (Full access, so nothing asks on mac) and sub-agent setting",
  );
});

test("the stays column names the session, checkpoints, folder and terminals", () => {
  const lines = staysLines(readyPreview());

  assert.equal(lines.length, 4);
  assert.ok(lines[1]?.includes("only works for turns after the move"));
  assert.equal(lines[2], "The folder on vps and its worktree");
});

test("the folder line names the new worktree and the patch, or what is missing", () => {
  assert.deepEqual(folderLine(readyPreview()), {
    text: "New worktree on branch feat/parser in markhor; 3 uncommitted files carried as a patch (1.2 KB)",
    addProject: false,
  });
  assert.deepEqual(folderLine(refusedPreview()), {
    text: "Add this repo on mac first",
    addProject: true,
  });
  assert.deepEqual(folderLine({ ...readyPreview(), folder: { state: "none" } }), {
    text: "No folder: files stay on vps",
    addProject: false,
  });
});

test("the branch line follows the refusals, and a chat with no folder has none", () => {
  assert.equal(branchLine(readyPreview()), "Branch feat/parser is on the remote");
  assert.equal(
    branchLine(refusing("branch_not_pushed", "x")),
    "Branch feat/parser has commits that are not pushed",
  );
  assert.equal(
    branchLine(refusing("branch_not_on_remote", "x")),
    "Branch feat/parser is not on the remote yet",
  );
  assert.equal(branchLine({ ...readyPreview(), folder: { state: "none" } }), null);
});

test("the agent line shows the target's status, off, or no managed CLI", () => {
  assert.equal(agentLine(readyPreview()), "Claude Code on mac: ready");
  assert.equal(agentLine(refusedPreview()), "Codex on mac: signed out");
  assert.equal(
    agentLine({ ...readyPreview(), target_agent: { enabled: false, status: null } }),
    "Claude Code is off on mac",
  );
  assert.equal(
    agentLine({ ...readyPreview(), target_agent: { enabled: true, status: null } }),
    "Claude Code on mac: ready",
  );
});

test("machine ids are swapped for their labels", () => {
  const labelled = withMachineLabels(readyPreview(), "VPS", "Mac");
  const lines = staysLines(labelled);

  assert.equal(lines[2], "The folder on VPS and its worktree");
  assert.equal(labelled.target_name, "Mac");
});

test("the reason is hidden only when the refusal list already shows it", () => {
  assert.equal(whyIsRepeated({ kind: "ready", preview: refusedPreview() }), true);
  assert.equal(whyIsRepeated({ kind: "loading" }), false);
  assert.equal(whyIsRepeated({ kind: "failed", message: "x" }), false);
});
