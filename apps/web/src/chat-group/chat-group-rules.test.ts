import assert from "node:assert/strict";
import { test } from "node:test";

import { PERMISSION_MODES } from "../contract/agent/agent-controls-contract.ts";
import { HARNESSES, type Harness } from "../contract/agent/harness-contract.ts";
import { AGENT_SUPPORT } from "../controls/agent-controls.ts";
import {
  checkChatGroup,
  IN_FOLDER_BLOCKED,
  openSeatRefusal,
  permissionFor,
} from "./chat-group-rules.ts";
import type { ChatGroupTarget } from "./chat-group-target.ts";

const rank = (mode: (typeof PERMISSION_MODES)[number]): number => PERMISSION_MODES.indexOf(mode);

const WORKTREE_CHAT = { projectId: "p1", worktree: true };
const FOLDER_CHAT = { projectId: "p1", worktree: false };
const NO_PROJECT = { projectId: null, worktree: false };

function targets(...harnesses: Harness[]): ChatGroupTarget[] {
  return harnesses.map((harness) => ({ harness, model: null, effort: null }));
}

test("one target is refused, since a compare needs at least two", () => {
  const check = checkChatGroup(targets("claude"), WORKTREE_CHAT);

  assert.equal(check.kind, "blocked");
});

test("five targets are refused instead of cut", () => {
  const check = checkChatGroup(
    targets("claude", "codex", "claude", "codex", "claude"),
    WORKTREE_CHAT,
  );

  assert.equal(check.kind, "blocked");
});

test("a worktree chat in a git project places each agent in its own worktree", () => {
  const check = checkChatGroup(targets("claude", "pi", "codex"), WORKTREE_CHAT);

  assert.deepEqual(check, { kind: "ok", placement: "worktree" });
});

test("a folder chat with every agent able to ask shares the folder in Ask mode", () => {
  const check = checkChatGroup(targets("claude", "codex"), FOLDER_CHAT);

  assert.deepEqual(check, { kind: "ok", placement: "in_folder" });
});

test("a projectless chat shares its folder the same way", () => {
  assert.deepEqual(checkChatGroup(targets("claude", "claude"), NO_PROJECT), {
    kind: "ok",
    placement: "in_folder",
  });
});

test("pi in a shared folder is blocked with the exact text, since pi has no Ask mode", () => {
  const check = checkChatGroup(targets("claude", "pi"), FOLDER_CHAT);

  assert.equal(check.kind, "blocked");
  assert.equal(check.kind === "blocked" && check.message, IN_FOLDER_BLOCKED);
  assert.equal(
    IN_FOLDER_BLOCKED,
    "Several agents can't write one folder at once; pick a git project",
  );
});

test("the blocked check names the agent that cannot ask, so the fix is clear", () => {
  const check = checkChatGroup(targets("claude", "pi"), NO_PROJECT);

  assert.equal(check.kind === "blocked" && check.because, "Pi has no Ask mode.");
});

test("worktrees send no permission mode, so each agent keeps its own start mode", () => {
  for (const harness of HARNESSES) {
    assert.equal(permissionFor(harness, "worktree"), null);
  }
});

test("a shared folder sends ask for every agent that has it", () => {
  assert.equal(permissionFor("claude", "in_folder"), "ask");
  assert.equal(permissionFor("codex", "in_folder"), "ask");
});

test("no sent mode is ever above the agent's start mode", () => {
  for (const harness of HARNESSES) {
    for (const placement of ["worktree", "in_folder"] as const) {
      const sent = permissionFor(harness, placement);

      if (sent !== null) {
        assert.ok(rank(sent) <= rank(AGENT_SUPPORT[harness].native), `${harness} ${placement}`);
      }
    }
  }
});

test("an agent without ask never gets ask sent, so pi is not given a mode it lacks", () => {
  assert.equal(permissionFor("pi", "in_folder"), null);
});

test("files are refused while the open chat sits out, since the server shares them from it", () => {
  assert.match(openSeatRefusal("out", 1) ?? "", /Include it/);
  assert.equal(openSeatRefusal("out", 0), null);
  assert.equal(openSeatRefusal("in", 2), null);
});
