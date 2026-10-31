import type { ApiResult } from "../../api/markhor-api.ts";
import type { BaseCandidate, BaseList } from "../../contract/git/worktree-base-contract.ts";
import type { ReusableList } from "../../contract/git/worktree-edit-contract.ts";
import type {
  ProjectEnvCopy,
  SetProjectEnvCopy,
  SetWorktreeSettings,
  WorktreeSettings,
} from "../../contract/git/worktree-settings-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { liveProject } from "./mock-workspace-state.ts";

const COMMIT = "9fceb02d0ae598e95dc970b74767f19372d61a8e";

const LOCAL_EXTRA = ["develop", "feature/billing", "fix/queue-race"];

const REMOTE = ["origin/main", "origin/develop", "origin/release-2.4"];

function candidate(name: string, kind: "local" | "remote", flags: Partial<BaseCandidate>) {
  return { name, kind, commit: COMMIT, current: false, is_default: false, ...flags };
}

export function listMockBases(journal: MockJournal, projectId: string): ApiResult<BaseList> {
  const project = liveProject(journal.workspace, projectId);

  if (!project) {
    return rejection(journal, "not_found", "project not found");
  }

  const bases = [
    candidate(project.branch, "local", { current: true, is_default: true }),
    ...LOCAL_EXTRA.map((name) => candidate(name, "local", {})),
    ...REMOTE.map((name) => candidate(name, "remote", { is_default: name === "origin/main" })),
  ];

  return ok(200, {
    environment_id: journal.environmentId,
    current: project.branch,
    default_branch: project.branch,
    detached: false,
    bases,
  });
}

/* archived, clean, unmerged folders: what the server offers */
export function listMockReusable(journal: MockJournal, projectId: string): ApiResult<ReusableList> {
  if (!liveProject(journal.workspace, projectId)) {
    return rejection(journal, "not_found", "project not found");
  }

  const worktrees = [...journal.workspace.worktrees.values()]
    .filter((each) => each.project_id === projectId && each.kind === "folder")
    .filter((each) => each.state === "abandoned" && each.uncommitted === 0 && each.unpushed === 0)
    .map((each) => ({
      worktree_id: each.worktree_id,
      branch: each.branch,
      base_branch: each.base_branch,
      path: each.path,
      title: journal.conversations.get(each.conversation_id)?.title ?? "Archived chat",
    }));

  return ok(200, { environment_id: journal.environmentId, worktrees });
}

export function getMockWorktreeSettings(journal: MockJournal): ApiResult<WorktreeSettings> {
  return ok(200, {
    ...journal.workspace.worktreeSettings,
    environment_id: journal.environmentId,
  });
}

/* absent keeps; empty resets; zero idle_days disables */
export function setMockWorktreeSettings(
  journal: MockJournal,
  body: SetWorktreeSettings,
): ApiResult<WorktreeSettings> {
  const current = journal.workspace.worktreeSettings;
  const root = body.worktrees_root;

  if (root !== undefined && root !== "" && !root.startsWith("/") && !root.startsWith("~")) {
    return rejection(journal, "invalid", "the worktrees folder must be an absolute path");
  }

  const previous =
    root !== undefined && current.worktrees_root !== null && current.worktrees_root !== root
      ? [current.worktrees_root, ...current.previous_roots].slice(0, 5)
      : current.previous_roots;

  journal.workspace.worktreeSettings = {
    ...current,
    worktree_branch_prefix:
      body.worktree_branch_prefix === undefined
        ? current.worktree_branch_prefix
        : body.worktree_branch_prefix || "markhor/",
    worktrees_root: root === undefined ? current.worktrees_root : root || null,
    previous_roots: previous,
    cleanup_after_merge: body.cleanup_after_merge ?? current.cleanup_after_merge,
    idle_days: body.idle_days === undefined ? current.idle_days : body.idle_days || null,
  };

  return getMockWorktreeSettings(journal);
}

export function getMockEnvCopy(journal: MockJournal, projectId: string): ApiResult<ProjectEnvCopy> {
  if (!liveProject(journal.workspace, projectId)) {
    return rejection(journal, "not_found", "project not found");
  }

  return ok(200, {
    environment_id: journal.environmentId,
    project_id: projectId,
    paths: journal.workspace.envCopy.get(projectId) ?? [".env", ".env.local"],
  });
}

export function setMockEnvCopy(
  journal: MockJournal,
  projectId: string,
  body: SetProjectEnvCopy,
): ApiResult<ProjectEnvCopy> {
  const bad = body.paths.find((path) => path.startsWith("/") || path.split("/").includes(".."));

  if (bad !== undefined) {
    return rejection(journal, "invalid", `${bad} must stay inside the project`);
  }

  journal.workspace.envCopy.set(projectId, body.paths);

  return getMockEnvCopy(journal, projectId);
}
