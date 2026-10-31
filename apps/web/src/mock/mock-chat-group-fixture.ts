import assert from "node:assert/strict";

import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import type { CreateChatGroup } from "../contract/conversation/chat-group-request-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { buildGroupRequest, newChatGroupIds } from "../chat-group/chat-group-request.ts";
import type { ChatGroupTarget } from "../chat-group/chat-group-target.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";

export function value<T>(result: ApiResult<T>): T {
  assert.equal(result.kind, "ok", JSON.stringify(result));
  assert.ok(result.kind === "ok");

  return result.value;
}

export function errorOf(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));

  return result.error.error;
}

export type GroupSetup = { api: MockApi; openChat: string; projectId: string };

export async function groupSetup(harnesses: readonly Harness[] = ["claude", "codex"]) {
  const api = createMockApi({ stepDelayMs: 1, harnesses });
  const project = value(
    await api.createProject({ project_id: uuidV7(), name: "site", default_harness: null }),
  ).project;
  const openChat = uuidV7();

  value(
    await api.createConversation({
      conversation_id: openChat,
      title: null,
      cwd: null,
      harness: "claude",
      project_id: project.project_id,
      mode: "worktree",
    }),
  );

  return { api, openChat, projectId: project.project_id };
}

export function groupBody(
  setup: GroupSetup,
  targets: readonly ChatGroupTarget[],
  patch: Partial<CreateChatGroup> = {},
): CreateChatGroup {
  const request = buildGroupRequest(newChatGroupIds(setup.openChat, targets.length), {
    text: "Fix the flaky login test.",
    projectId: setup.projectId,
    placement: "worktree",
    targets,
    attachments: [],
    imagesAsFiles: false,
  });

  return { ...request, ...patch };
}

export const THREE: ChatGroupTarget[] = [
  { harness: "claude", model: "opus", effort: null },
  { harness: "codex", model: null, effort: null },
  { harness: "claude", model: "sonnet", effort: null },
];

export async function later(ms: number): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, ms));
}
