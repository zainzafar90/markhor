import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readAgentCliList } from "./agent/agent-cli-contract.ts";
import { readModelsReply } from "./agent/model-list-contract.ts";
import { readCreateChatGroup } from "./conversation/chat-group-request-contract.ts";
import { readCreateScheduleTask } from "./schedule/schedule-request-contract.ts";
import { readCopyAttachment } from "./workspace/attachment-contract.ts";
import { readEvent } from "./run/event-contract.ts";
import { readTurnList } from "./git/turn-diff-contract.ts";
import { readTodoListReply } from "./run/todo-contract.ts";
import { readBlockPage } from "./run/block-contract.ts";
import { readProjectReply } from "./workspace/project-contract.ts";
import { readStartTransferRequest } from "./transfer/transfer-contract.ts";
import { readTransferPreview } from "./transfer/transfer-preview-contract.ts";

const LEGACY_DIR = new URL("../../../../crates/contract/fixtures/legacy/", import.meta.url);

function legacy(file: string): unknown {
  return JSON.parse(readFileSync(new URL(file, LEGACY_DIR), "utf8"));
}

test("a model list without a window reads as unknown", () => {
  const reply = readModelsReply(legacy("reply-models-before-window.json"));

  assert.equal(reply.agents[0]?.models?.[0]?.context_window, null);
  assert.equal(reply.agents[0]?.models?.[0]?.accepts_images, null);
});

test("a to-do list and its event without an explanation read as none", () => {
  const reply = readTodoListReply(legacy("reply-todos-before-explanation.json"));
  const event = readEvent(
    JSON.parse(
      readFileSync(
        new URL("../../../../crates/contract/fixtures/event-run-todos.json", import.meta.url),
        "utf8",
      ),
    ),
  );

  assert.equal(reply.explanation, null);
  assert.ok(event.type === "run.todos" && event.data.explanation === null);
});

test("an agent list without update facts reads as not looked up", () => {
  const list = readAgentCliList(legacy("reply-agent-cli-list-before-update-check.json"));

  assert.ok(list.agents.every((agent) => agent.latest_version === null));
  assert.ok(list.agents.every((agent) => agent.update_available === null));
});

test("a turn list without start facts reads them from the state", () => {
  const list = readTurnList(legacy("reply-turn-list-before-start-saved.json"));

  assert.deepEqual(
    list.turns.map((turn) => turn.start_saved),
    [true, true, false, true],
  );
});

test("a copy request without a destination keeps the owner", () => {
  assert.deepEqual(readCopyAttachment(legacy("attachment-copy-before-destination.json")), {});
});

test("an active run without its command reads without one", () => {
  const page = readBlockPage(legacy("block-page-active-run-before-command.json"));

  assert.equal(page.active_run?.command_id, undefined);
  assert.ok(page.active_run?.run_id);
});

test("a scheduled new chat without an ACP agent reads as none", () => {
  const body = readCreateScheduleTask(legacy("schedule-task-create-before-acp-agent.json"));

  assert.ok(body.target.kind === "new_chat" && body.target.acp_agent === undefined);
});

test("a group without ACP agents reads as none", () => {
  const body = readCreateChatGroup(legacy("chat-group-create-before-acp-agent.json"));

  assert.ok(body.targets.every((target) => target.acp_agent === undefined));
});

test("a project without chat defaults reads as having none", () => {
  const reply = readProjectReply(legacy("reply-project-before-defaults.json"));

  assert.equal(reply.project.default_acp_agent, undefined);
  assert.equal(reply.project.default_account_id, undefined);
});

test("a move without an account reads as the Default account", () => {
  const start = readStartTransferRequest(legacy("transfer-start-before-account.json"));
  const shown = readTransferPreview(legacy("reply-transfer-preview-before-accounts.json"));

  assert.equal(start.target_account, undefined);
  assert.deepEqual(shown.target_accounts, []);
});
