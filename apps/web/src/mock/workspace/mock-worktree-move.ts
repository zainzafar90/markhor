import { uuidV7 } from "../../api/uuid-v7.ts";
import type { ApiResult } from "../../api/api-result.ts";
import type { MovedFolderReply, WorktreeSetup } from "../../contract/git/worktree-edit-contract.ts";
import type { MockConversation, MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { addMockWorktree, setWorktreeState } from "./mock-worktrees.ts";
import { liveProject } from "./mock-workspace-state.ts";
import { emitWorkspace } from "./mock-workspace-emit.ts";

const RERUN_MS = 1_800;

function setupOf(journal: MockJournal, conversationId: string): WorktreeSetup {
  return (
    journal.workspace.setups.get(conversationId) ?? {
      environment_id: journal.environmentId,
      conversation_id: conversationId,
      steps: [],
      run_id: null,
    }
  );
}

export function getMockSetup(journal: MockJournal, conversationId: string) {
  return ok(200, { ...setupOf(journal, conversationId), environment_id: journal.environmentId });
}

export function cancelMockSetup(
  journal: MockJournal,
  conversationId: string,
): ApiResult<WorktreeSetup> {
  const setup = setupOf(journal, conversationId);
  const steps = setup.steps.map((step) =>
    step.status === "running" || step.status === "pending"
      ? { ...step, status: "cancelled" as const, detail: "Cancelled" }
      : step,
  );

  journal.workspace.setups.set(conversationId, { ...setup, steps, run_id: null });

  return getMockSetup(journal, conversationId);
}

export function rerunMockSetup(
  journal: MockJournal,
  conversationId: string,
): ApiResult<WorktreeSetup> {
  const runId = uuidV7();
  const running: WorktreeSetup = {
    ...setupOf(journal, conversationId),
    steps: [
      { stage: "copy_files", status: "succeeded", detail: "2 files copied" },
      { stage: "script", status: "running", detail: null },
    ],
    run_id: runId,
  };

  journal.workspace.setups.set(conversationId, running);
  setTimeout(() => {
    const latest = journal.workspace.setups.get(conversationId);

    if (latest?.run_id === runId) {
      journal.workspace.setups.set(conversationId, {
        ...latest,
        steps: [
          running.steps[0]!,
          { stage: "script", status: "succeeded", detail: "pnpm install" },
        ],
        run_id: null,
      });
    }
  }, RERUN_MS);

  return getMockSetup(journal, conversationId);
}

function movable(
  journal: MockJournal,
  conversationId: string,
): MockConversation | ApiResult<never> {
  const chat = journal.conversations.get(conversationId);

  if (!chat) {
    return rejection(journal, "not_found", "conversation not found");
  }

  return chat.activeRun
    ? rejection(journal, "run_active", "a run is active in this chat; wait for it to end")
    : chat;
}

function moved(journal: MockJournal, chat: MockConversation, previous: string): MovedFolderReply {
  emitWorkspace(journal, chat.id, {
    type: "conversation.folder_changed",
    data: { previous_cwd: previous, cwd: chat.cwd, worktree_id: chat.worktreeId },
  });

  return {
    environment_id: journal.environmentId,
    conversation_id: chat.id,
    cwd: chat.cwd,
    worktree_id: chat.worktreeId,
  };
}

export function moveMockToLocal(
  journal: MockJournal,
  conversationId: string,
): ApiResult<MovedFolderReply> {
  const chat = movable(journal, conversationId);

  if ("kind" in chat) {
    return chat;
  }

  const worktree = journal.workspace.worktrees.get(chat.worktreeId ?? "");
  const project = liveProject(journal.workspace, chat.projectId ?? "");

  if (!worktree || !project || worktree.kind !== "folder") {
    return rejection(journal, "invalid", "this chat is not in a worktree folder");
  }

  if ((worktree.uncommitted ?? 0) > 3) {
    return rejection(
      journal,
      "invalid",
      "the project checkout already changed src/lib.rs and README.md; commit or stash them there first",
    );
  }

  const previous = chat.cwd;

  chat.cwd = project.path;
  chat.worktreeId = null;
  setWorktreeState(journal, worktree, "removed");

  return ok(200, moved(journal, chat, previous));
}

export function moveMockToWorktree(
  journal: MockJournal,
  conversationId: string,
): ApiResult<MovedFolderReply> {
  const chat = movable(journal, conversationId);

  if ("kind" in chat) {
    return chat;
  }

  const project = liveProject(journal.workspace, chat.projectId ?? "");

  if (!project || chat.worktreeId !== null) {
    return rejection(journal, "invalid", "this chat is not in the project checkout");
  }

  const previous = chat.cwd;
  const worktree = addMockWorktree(journal, project, chat.id, "folder");

  chat.cwd = worktree.path;
  chat.worktreeId = worktree.worktree_id;

  return ok(200, moved(journal, chat, previous));
}
