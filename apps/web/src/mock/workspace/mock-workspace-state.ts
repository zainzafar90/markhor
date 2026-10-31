import type { BrowseEntry } from "../../contract/workspace/browse-contract.ts";
import type { EventBody, MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { DiffFile } from "../../contract/git/git-contract.ts";
import type { Project } from "../../contract/workspace/project-contract.ts";
import type { UntrackedWorktree, Worktree } from "../../contract/git/worktree-contract.ts";
import type { WorktreeSetup } from "../../contract/git/worktree-edit-contract.ts";
import type {
  SetProjectNewChats,
  WorktreeSettings,
} from "../../contract/git/worktree-settings-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import type { MockTurnDiff } from "./mock-turn-diff.ts";

export type MockProject = Project & {
  removedAt: string | null;
  isGitRepo: boolean;
  remoteUrl: string | null;
  branch: string;
};

/* commits: made by publish, ahead of base */
export type MockWorktree = Worktree & {
  uncommitted: number | null;
  unpushed: number | null;
  commits: number;
  merged: boolean;
  sizeBytes?: number | null;
};

export const PUBLISH_FAULTS = [
  "none",
  "gh_missing",
  "gh_logged_out",
  "push_rejected",
  "git_timeout",
] as const;

export type PublishFault = (typeof PUBLISH_FAULTS)[number];

/* dirs: relative path to its direct children */
export type MockWorkspace = {
  home: string;
  projectsRoot: string;
  projects: Map<string, MockProject>;
  worktrees: Map<string, MockWorktree>;
  untracked: UntrackedWorktree[];
  dirs: Map<string, BrowseEntry[]>;
  diffs: Map<string, DiffFile[]>;
  turnDiffs: Map<string, MockTurnDiff[]>;
  publishFault: PublishFault;
  nextPr: number;
  worktreeSettings: WorktreeSettings;
  envCopy: Map<string, string[]>;
  newChats: Map<string, SetProjectNewChats>;
  setups: Map<string, WorktreeSetup>;
};

export function createWorkspace(home: string): MockWorkspace {
  return {
    home,
    projectsRoot: `${home}/projects`,
    projects: new Map(),
    worktrees: new Map(),
    untracked: [],
    dirs: new Map([
      ["", [{ name: "projects", is_dir: true, is_git_repo: false }]],
      ["projects", []],
    ]),
    diffs: new Map(),
    turnDiffs: new Map(),
    publishFault: "none",
    nextPr: 1,
    worktreeSettings: {
      environment_id: "",
      worktree_branch_prefix: "markhor/",
      worktrees_root: null,
      previous_roots: [],
      cleanup_after_merge: true,
      idle_days: null,
    },
    envCopy: new Map(),
    newChats: new Map(),
    setups: new Map(),
  };
}

/* home-relative path, or null outside home */
export function relativeToHome(workspace: MockWorkspace, path: string): string | null {
  if (path === workspace.home) {
    return "";
  }

  if (!path.startsWith(`${workspace.home}/`) || path.split("/").includes("..")) {
    return null;
  }

  return path.slice(workspace.home.length + 1).replace(/\/+$/, "");
}

export function isMockDir(workspace: MockWorkspace, path: string): boolean {
  const relative = relativeToHome(workspace, path);

  return relative !== null && workspace.dirs.has(relative);
}

/* adds a folder and its parents to the fake tree */
export function addMockDir(workspace: MockWorkspace, relative: string, isGitRepo: boolean): void {
  const parts = relative.split("/");

  parts.forEach((name, index) => {
    const parent = parts.slice(0, index).join("/");
    const self = parts.slice(0, index + 1).join("/");
    const siblings = workspace.dirs.get(parent) ?? [];
    const last = index === parts.length - 1;

    if (!siblings.some((entry) => entry.name === name)) {
      siblings.push({ name, is_dir: true, is_git_repo: last && isGitRepo });
    }

    workspace.dirs.set(parent, siblings);

    if (!workspace.dirs.has(self)) {
      workspace.dirs.set(self, []);
    }
  });
}

export function liveProject(workspace: MockWorkspace, projectId: string): MockProject | null {
  const project = workspace.projects.get(projectId);

  return project && project.removedAt === null ? project : null;
}

export function liveWorktreeOf(
  workspace: MockWorkspace,
  conversationId: string,
): MockWorktree | null {
  return (
    [...workspace.worktrees.values()].find(
      (worktree) => worktree.conversation_id === conversationId && worktree.state !== "removed",
    ) ?? null
  );
}

/* journals events outside any chat's transcript */
export function emitWorkspace(
  journal: MockJournal,
  conversationId: string | null,
  body: EventBody,
): void {
  journal.seq += 1;

  const event: MarkhorEvent = {
    environment_id: journal.environmentId,
    journal_generation: journal.generation,
    seq: journal.seq,
    conversation_id: conversationId,
    run_id: null,
    command_id: null,
    at: new Date().toISOString().replace(/\.\d{3}Z$/, "Z"),
    ...body,
  };

  journal.events.push(event);
  journal.listeners.forEach((listener) => listener(event));
}
