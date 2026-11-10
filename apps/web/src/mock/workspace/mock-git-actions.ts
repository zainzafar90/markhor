import type { ApiResult } from "../../api/api-result.ts";
import type {
  GitActionReply,
  GitActionRequest,
  GitMergeBody,
} from "../../contract/git/git-action-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { rejection } from "../mock-reply.ts";
import { gitTarget } from "./mock-git.ts";
import { commitOrPush } from "./mock-git-commit.ts";
import { chooseMockMethod, rememberMockMethod } from "./mock-git-merge.ts";
import { prUrl, progress, reply, type Scene } from "./mock-git-scene.ts";
import { branchOf, gitExtra } from "./mock-git-status.ts";
import { setWorktreeState } from "./mock-worktrees.ts";
import { liveWorktreeOf } from "./mock-workspace-state.ts";

function openPr(scene: Scene): ApiResult<GitActionReply> {
  const { journal, extra, worktree } = scene;
  const existing = worktree?.pr_number ?? extra.prNumber;

  if (existing === null && !extra.pushed) {
    return rejection(journal, "invalid", "push the branch before opening a pull request");
  }

  const number = existing ?? journal.workspace.nextPr++;
  const url = prUrl(scene, number);

  if (existing === null) {
    progress(scene, "open_pr", "pr");
    extra.prNumber = number;

    if (worktree) {
      worktree.pr_number = number;
      worktree.pr_url = url;
    }
  }

  const more = { branch: scene.branch, pr_url: url, pr_number: number };

  return reply(scene, "open_pr", existing === null, more);
}

function mergePr(scene: Scene, body: GitMergeBody): ApiResult<GitActionReply> {
  const { journal, extra, worktree } = scene;
  const number = worktree?.pr_number ?? extra.prNumber;

  if (number === null) {
    return rejection(journal, "pr_not_found", "this branch has no pull request on GitHub");
  }

  if (number !== body.pr_number) {
    return rejection(
      journal,
      "pr_not_found",
      `#${body.pr_number} is not this branch's pull request`,
    );
  }

  if (extra.head !== body.head) {
    return rejection(journal, "pr_head_moved", "the pull request has new commits");
  }

  const method = chooseMockMethod(journal, body.method, scene.target.conversation.projectId);

  if (typeof method !== "string") {
    return method;
  }

  if (extra.checks !== "passing" && extra.checks !== "none" && !body.confirmed) {
    return rejection(journal, "confirm_required", `Checks are ${extra.checks}. Merge anyway?`);
  }

  rememberMockMethod(journal, method);
  progress(scene, "merge", "merge");
  extra.prState = "merged";

  if (worktree) {
    setWorktreeState(journal, worktree, "merged");
  }

  return reply(scene, "merge", true, { branch: scene.branch, pr_number: number });
}

function mergeBase(scene: Scene, base: string): ApiResult<GitActionReply> {
  const { journal, worktree } = scene;

  if (worktree?.kind !== "folder" || worktree.base_branch !== base) {
    return rejection(journal, "invalid", "only a worktree chat merges into its base");
  }

  progress(scene, "merge", "merge");
  setWorktreeState(journal, worktree, "merged");

  return reply(scene, "merge", true, { branch: scene.branch });
}

function moveBranch(scene: Scene, make: boolean, raw: string): ApiResult<GitActionReply> {
  const { journal, extra, target, worktree } = scene;
  const name = raw.trim();

  if (worktree?.kind === "folder") {
    return rejection(journal, "unsupported", "a worktree chat keeps its own branch");
  }

  if (name === "" || name.startsWith("-")) {
    return rejection(journal, "invalid", "that is not a usable branch name");
  }

  if (!make && name !== target.project.branch && !extra.branches.includes(name)) {
    return rejection(journal, "invalid", `there is no local branch ${name}`);
  }

  if (make) {
    extra.branches.push(name);
  }

  extra.current = name;

  const action = make ? "new_branch" : "switch";

  progress(scene, action, "branch");

  return reply(scene, action, true, { branch: name });
}

function syncBranch(scene: Scene, pull: boolean): ApiResult<GitActionReply> {
  const action = pull ? "pull" : "fetch";

  if (pull && !scene.extra.pushed) {
    return rejection(
      scene.journal,
      "invalid",
      "this branch has no upstream; push it first to set one",
    );
  }

  progress(scene, action, action);

  return reply(scene, action, !pull, { branch: scene.branch });
}

export function mockGitAction(
  journal: MockJournal,
  id: string,
  request: GitActionRequest,
): ApiResult<GitActionReply> {
  const target = gitTarget(journal, id);

  if ("kind" in target) {
    return target;
  }

  if (target.conversation.activeRun) {
    return rejection(journal, "run_active", "wait for the run to finish");
  }

  const extra = gitExtra(journal, id);
  const scene = {
    journal,
    id,
    target,
    extra,
    worktree: liveWorktreeOf(journal.workspace, id),
    branch: branchOf(journal, target, extra),
  };

  switch (request.action) {
    case "commit":
    case "push": {
      const { confirmed, branch_off: branchOff } = request.body;

      return commitOrPush(scene, request.action, { confirmed, branchOff });
    }
    case "pr": {
      return openPr(scene);
    }
    case "merge": {
      return mergePr(scene, request.body);
    }
    case "merge-base": {
      return mergeBase(scene, request.body.base);
    }
    case "fetch":
    case "pull": {
      return syncBranch(scene, request.action === "pull");
    }
    case "switch":
    case "branch": {
      return moveBranch(scene, request.action === "branch", request.body.name);
    }
  }
}
