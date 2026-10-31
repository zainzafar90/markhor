import { nativeControls } from "../controls/agent-controls.ts";
import type { CreateConversation } from "../contract/conversation/conversation-contract.ts";
import type { ConversationCreatedReply } from "../contract/conversation/conversation-created-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { BaseFetch } from "../contract/git/worktree-base-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { emit, nowIso, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { namedBranchProblem } from "./workspace/mock-worktree-named-create.ts";
import { continueInWorktree, mockBaseFetch, reusableFor } from "./workspace/mock-worktree-reuse.ts";
import {
  attachMockWorktree,
  placeMockChat,
  touchMockProject,
  type Placement,
} from "./workspace/mock-chat-placement.ts";
import { withMockNewChats } from "./workspace/mock-new-chats.ts";

function cwdFor(body: CreateConversation, placement: Placement): string {
  const { project } = placement;

  if (project === null) {
    return body.cwd ?? `/mock/scratch/${body.conversation_id}`;
  }

  return body.mode === "worktree"
    ? `${project.path}/.markhor-worktrees/${body.conversation_id}`
    : project.path;
}

function newMockConversation(body: CreateConversation, placement: Placement): MockConversation {
  return {
    id: body.conversation_id,
    title: body.title ?? "New chat",
    titleSource: null,
    cwd: cwdFor(body, placement),
    requestedTitle: body.title,
    requestedCwd: body.cwd,
    requestedBranch: body.branch,
    harness: placement.harness,
    subagents: body.subagents ?? (placement.harness === "codex" ? "off" : "on"),
    defaultModel: "default",
    controls: nativeControls(placement.harness),
    blocks: [],
    positions: new Map(),
    queue: [],
    pausedReason: null,
    pausedBy: null,
    activeRun: null,
    revision: 0,
    lastActivityAt: nowIso(),
    projectId: body.project_id,
    worktreeId: null,
    mode: body.mode,
    archivedAt: null,
  };
}

function sameBody(existing: MockConversation, body: CreateConversation, harness: Harness): boolean {
  return (
    existing.requestedTitle === body.title &&
    existing.requestedCwd === body.cwd &&
    (body.branch === undefined || existing.requestedBranch === body.branch) &&
    existing.harness === harness &&
    existing.projectId === body.project_id &&
    existing.mode === body.mode
  );
}

function reply(
  journal: MockJournal,
  conversation: MockConversation,
  replayed: boolean,
  baseFetch?: BaseFetch,
): ApiResult<ConversationCreatedReply> {
  return ok(replayed ? 200 : 201, {
    environment_id: journal.environmentId,
    replayed,
    conversation_id: conversation.id,
    title: conversation.title,
    cwd: conversation.cwd,
    default_model: conversation.defaultModel,
    harness: conversation.harness,
    project_id: conversation.projectId,
    worktree_id: conversation.worktreeId,
    subagents: conversation.subagents,
    ...(baseFetch === undefined ? {} : { base_fetch: baseFetch }),
  });
}

/* idempotent by id; a different body conflicts */
export function createMockConversation(
  journal: MockJournal,
  request: CreateConversation,
): ApiResult<ConversationCreatedReply> {
  const body = withMockNewChats(journal, request);
  const placement = placeMockChat(journal, body);

  if ("kind" in placement) {
    return placement;
  }

  const { harness, project } = placement;

  if (!journal.harnesses.includes(harness)) {
    return rejection(journal, "unsupported", `harness ${harness} is not enabled`);
  }

  const existing = journal.conversations.get(body.conversation_id);

  if (existing) {
    return sameBody(existing, body, harness)
      ? reply(journal, existing, true)
      : rejection(
          journal,
          "conversation_id_conflict",
          "conversation_id was used with a different body",
        );
  }

  const branchProblem = namedBranchProblem(journal, body);

  if (branchProblem !== null) {
    return rejection(journal, "invalid", branchProblem);
  }

  const reuseResult = reusableFor(journal, body);

  if (reuseResult.kind !== "ok") {
    return reuseResult;
  }

  const reuse = reuseResult.value;

  const conversation = newMockConversation(body, placement);

  journal.conversations.set(conversation.id, conversation);
  emit(
    journal,
    conversation,
    { runId: null, commandId: null },
    {
      type: "conversation.created",
      data: {
        title: conversation.title,
        default_model: conversation.defaultModel,
        cwd: conversation.cwd,
        harness,
        project_id: conversation.projectId,
        subagents: conversation.subagents,
      },
    },
  );

  if (project !== null && body.mode === "worktree" && reuse !== null) {
    continueInWorktree(conversation, reuse);
  } else if (project !== null && body.mode === "worktree") {
    attachMockWorktree(journal, conversation, project, body.base, body.branch);
  }

  touchMockProject(journal, conversation.projectId);

  const fetched = body.mode === "worktree" && reuse === null ? mockBaseFetch(body.base) : undefined;

  return reply(journal, conversation, false, fetched);
}
