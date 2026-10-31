import type {
  SetWorktreeSettings,
  WorktreeSettings,
} from "../../contract/git/worktree-settings-contract.ts";
import { branchProblem } from "../new-chat/branch-name.ts";

export type SettingsDraft = {
  prefix: string;
  /* empty: the default folder inside each project */
  root: string;
  afterMerge: boolean;
  /* empty: the idle rule is off */
  idle: string;
};

export const MAX_IDLE_DAYS = 365;

export function draftOf(settings: WorktreeSettings): SettingsDraft {
  return {
    prefix: settings.worktree_branch_prefix,
    root: settings.worktrees_root ?? "",
    afterMerge: settings.cleanup_after_merge,
    idle: settings.idle_days === null ? "" : String(settings.idle_days),
  };
}

function idleDays(idle: string): number | null {
  const days = Number(idle);

  return idle.trim() !== "" && Number.isInteger(days) ? days : null;
}

export function draftProblem(draft: SettingsDraft): string | null {
  const refProblem = draft.prefix === "" ? null : branchProblem(`${draft.prefix}x`);

  if (refProblem !== null) {
    return `Branch prefix: ${refProblem}`;
  }

  if (draft.root !== "" && !/^(\/|~\/|~$)/.test(draft.root)) {
    return "Worktrees folder must be an absolute path, or start with ~.";
  }

  const days = idleDays(draft.idle);

  if (draft.idle.trim() !== "" && (days === null || days < 1 || days > MAX_IDLE_DAYS)) {
    return `Idle days must be a whole number from 1 to ${MAX_IDLE_DAYS}, or empty to turn it off.`;
  }

  return null;
}

/* only what changed; absent keeps, empty resets, zero turns idle off */
export function settingsChange(
  settings: WorktreeSettings,
  draft: SettingsDraft,
): SetWorktreeSettings {
  return draftChange(draftOf(settings), draft);
}

export function draftChange(before: SettingsDraft, draft: SettingsDraft): SetWorktreeSettings {
  return {
    ...(draft.prefix !== before.prefix && { worktree_branch_prefix: draft.prefix }),
    ...(draft.root !== before.root && { worktrees_root: draft.root }),
    ...(draft.afterMerge !== before.afterMerge && { cleanup_after_merge: draft.afterMerge }),
    ...(draft.idle !== before.idle && { idle_days: idleDays(draft.idle) ?? 0 }),
  };
}

/* the draft as it will read once a not-yet-confirmed change lands */
export function withChange(draft: SettingsDraft, change: SetWorktreeSettings): SettingsDraft {
  return {
    prefix: change.worktree_branch_prefix ?? draft.prefix,
    root: change.worktrees_root ?? draft.root,
    afterMerge: change.cleanup_after_merge ?? draft.afterMerge,
    idle: change.idle_days === undefined ? draft.idle : idleText(change.idle_days),
  };
}

function idleText(days: number): string {
  return days === 0 ? "" : String(days);
}

export function hasChange(change: SetWorktreeSettings): boolean {
  return Object.keys(change).length > 0;
}

/* one path per line, blanks and repeats dropped */
export function parseEnvList(text: string): string[] {
  const lines = text.split("\n").map((line) => line.trim());

  return [...new Set(lines.filter((line) => line !== ""))];
}

export function envListProblem(paths: readonly string[]): string | null {
  const bad = paths.find((path) => path.startsWith("/") || path.split("/").includes(".."));

  return bad === undefined ? null : `${bad} must be a path inside the project.`;
}
