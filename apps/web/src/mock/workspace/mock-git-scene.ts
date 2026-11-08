import type { ApiResult } from "../../api/api-result.ts";
import type {
  GitActionKind,
  GitActionReply,
  GitPhase,
} from "../../contract/git/git-action-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok } from "../mock-reply.ts";
import type { GitTarget } from "./mock-git.ts";
import type { MockGitExtra } from "./mock-git-status.ts";
import { type MockWorktree } from "./mock-workspace-state.ts";
import { emitWorkspace } from "./mock-workspace-emit.ts";

export type Done = Partial<Pick<GitActionReply, "branch" | "commit" | "pr_url" | "pr_number">>;

export type Scene = {
  journal: MockJournal;
  id: string;
  target: GitTarget;
  extra: MockGitExtra;
  worktree: MockWorktree | null;
  branch: string;
};

export function progress(scene: Scene, action: GitActionKind, phase: GitPhase): void {
  for (const state of ["started", "done"] as const) {
    emitWorkspace(scene.journal, scene.id, {
      type: "git.progress",
      data: { action, phase, state },
    });
  }
}

export function reply(
  scene: Scene,
  action: GitActionKind,
  done: boolean,
  more: Done,
): ApiResult<GitActionReply> {
  return ok(200, {
    environment_id: scene.journal.environmentId,
    conversation_id: scene.id,
    action,
    done,
    branch: more.branch ?? null,
    commit: more.commit ?? null,
    pr_url: more.pr_url ?? null,
    pr_number: more.pr_number ?? null,
    queued: false,
  });
}

export function prUrl(scene: Scene, number: number): string {
  return `${scene.target.project.remoteUrl ?? "https://github.com/zain/repo"}/pull/${number}`;
}
