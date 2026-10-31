import type {
  FolderPlan,
  MoveCounts,
  Refusal,
} from "../contract/transfer/transfer-preview-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { liveProject, liveWorktreeOf } from "./workspace/mock-workspace-state.ts";
import { gitExtra } from "./workspace/mock-git-status.ts";

const PATCH_BYTES_PER_FILE = 400;

export type FolderFacts = {
  folder: FolderPlan;
  refusals: Refusal[];
  /* the matching project on the target */
  targetProjectId: string | null;
};

export function moveCounts(chat: MockConversation): MoveCounts {
  const kept = chat.blocks.filter((block) => block.rewound === undefined);
  const users = kept.flatMap((block) => (block.kind === "user_text" ? [block] : []));
  const files = users.flatMap((block) => block.attachments ?? []);

  return {
    blocks: kept.length,
    turns: users.filter((block) => block.status !== "queued").length,
    bookmarks: users.filter((block) => block.bookmarked === true).length,
    queued: chat.queue.length,
    attachments: files.length,
    attachment_bytes: files.reduce((total, file) => total + file.size, 0),
  };
}

export function chatRefusals(
  chat: MockConversation,
  target: MockJournal,
  targetName: string,
): Refusal[] {
  const refusals: Refusal[] = [];

  if (chat.activeRun !== null) {
    refusals.push({ reason: "run_active", message: "Wait for the turn to end, or Stop it" });
  }

  if (chat.chatMove?.stage === "moving") {
    refusals.push({ reason: "already_moving", message: "This chat is already moving" });
  }

  if (!target.harnesses.includes(chat.harness)) {
    refusals.push({
      reason: "agent_off",
      message: `${HARNESS_LABEL[chat.harness]} is not enabled on ${targetName}`,
    });
  }

  return refusals;
}

function branchRefusal(source: MockJournal, chat: MockConversation): Refusal[] {
  const extra = gitExtra(source, chat.id);
  const worktree = liveWorktreeOf(source.workspace, chat.id);
  const unpushed = worktree?.unpushed ?? extra.unpushed;

  if (!(extra.pushed || worktree?.pr_number)) {
    return [{ reason: "branch_not_on_remote", message: "The branch is not on the remote yet" }];
  }

  return unpushed > 0
    ? [{ reason: "branch_not_pushed", message: `${unpushed} commit(s) are not pushed yet` }]
    : [];
}

export function folderFacts(
  source: MockJournal,
  chat: MockConversation,
  target: MockJournal,
  targetName: string,
): FolderFacts {
  const project = chat.projectId === null ? null : liveProject(source.workspace, chat.projectId);

  if (project === null) {
    return { folder: { state: "none" }, refusals: [], targetProjectId: null };
  }

  if (project.remoteUrl === null) {
    const message = `${project.name} has no git remote`;

    return {
      folder: { state: "none" },
      refusals: [{ reason: "no_remote", message }],
      targetProjectId: null,
    };
  }

  const match = [...target.workspace.projects.values()].find(
    (each) => each.removedAt === null && each.remoteUrl === project.remoteUrl,
  );

  if (match === undefined) {
    return {
      folder: { state: "missing", remote_url: project.remoteUrl },
      refusals: [{ reason: "project_missing", message: `Add this repo on ${targetName} first` }],
      targetProjectId: null,
    };
  }

  const worktree = liveWorktreeOf(source.workspace, chat.id);
  const files = gitExtra(source, chat.id).uncommitted ?? worktree?.uncommitted ?? 0;

  return {
    folder: {
      state: "matched",
      project_name: match.name,
      branch: worktree?.branch ?? project.branch,
      uncommitted_files: files,
      patch_bytes: files * PATCH_BYTES_PER_FILE,
    },
    refusals: branchRefusal(source, chat),
    targetProjectId: match.project_id,
  };
}
