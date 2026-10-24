import type { ConversationSummary } from "../contract/conversation-contract.ts";
import type { Project } from "../contract/project-contract.ts";
import type { WorktreeState } from "../contract/worktree-contract.ts";
import type { EnvStatus } from "../environments/environment-status.ts";
import { isSettled, type SidebarRow } from "./sidebar-rows.ts";
import type { CreationState } from "./use-conversation-creator.ts";

/* projects and chats are null until first loaded */
export type EnvSnapshot = {
  key: string;
  label: string;
  status: EnvStatus;
  projects: readonly Project[] | null;
  moreProjects: boolean;
  chats: readonly ConversationSummary[] | null;
  worktrees: ReadonlyMap<string, WorktreeState>;
};

/* null: not a worktree chat; unknown: state not loaded */
export type WorktreeMark = WorktreeState | "unknown" | null;

export type ChatRow = SidebarRow & {
  envKey: string;
  projectId: string | null;
  worktree: WorktreeMark;
};

export type ProjectGroup = {
  key: string;
  envKey: string;
  envLabel: string | null;
  offline: boolean;
  project: Project;
  active: ChatRow[];
  settled: ChatRow[];
};

export type Unreachable = { key: string; label: string; status: EnvStatus };

export type SidebarGroups = {
  projects: ProjectGroup[];
  hiddenProjects: number;
  moreProjects: boolean;
  chats: { active: ChatRow[]; settled: ChatRow[] };
  elsewhere: ChatRow[];
  unreachable: Unreachable[];
};

export function groupKey(envKey: string, projectId: string): string {
  return `${envKey}:${projectId}`;
}

function summaryRow(envKey: string, worktrees: EnvSnapshot["worktrees"]) {
  return (item: ConversationSummary): ChatRow => ({
    id: item.conversation_id,
    title: item.title,
    status: item.status,
    attention: item.attention,
    lastActivityAt: item.last_activity_at,
    known: true,
    envKey,
    projectId: item.project_id,
    worktree: item.worktree_id === null ? null : (worktrees.get(item.worktree_id) ?? "unknown"),
  });
}

function pendingRows(
  envs: readonly EnvSnapshot[],
  pending: ReadonlyMap<string, CreationState>,
): ChatRow[] {
  const known = new Set(
    envs.flatMap((env) => (env.chats ?? []).map((chat) => chat.conversation_id)),
  );

  return [...pending]
    .filter(([id]) => !known.has(id))
    .map(([id, state]) => ({
      id,
      title: "New chat",
      status: state.kind,
      attention: null,
      lastActivityAt: null,
      known: false,
      envKey: state.envKey,
      projectId: state.projectId,
      worktree: null,
    }));
}

function timeOf(at: string | null): number {
  return at === null ? Number.MAX_SAFE_INTEGER : Date.parse(at) || 0;
}

/* newest first; chats being created lead */
function byActivity(left: ChatRow, right: ChatRow): number {
  return timeOf(right.lastActivityAt) - timeOf(left.lastActivityAt);
}

function byProjectActivity(left: Project, right: Project): number {
  return (
    timeOf(right.last_active_at) - timeOf(left.last_active_at) ||
    right.project_id.localeCompare(left.project_id)
  );
}

function split(rows: readonly ChatRow[], now: number): { active: ChatRow[]; settled: ChatRow[] } {
  const sorted = rows.toSorted(byActivity);

  return {
    active: sorted.filter((row) => !isSettled(row, now)),
    settled: sorted.filter((row) => isSettled(row, now)),
  };
}

/* limit caps idle projects; busy ones always show */
export function sidebarGroups(
  envs: readonly EnvSnapshot[],
  pending: ReadonlyMap<string, CreationState>,
  now: number,
  limit: number,
): SidebarGroups {
  const multi = envs.length > 1;
  const rows = [
    ...pendingRows(envs, pending),
    ...envs.flatMap((env) => (env.chats ?? []).map(summaryRow(env.key, env.worktrees))),
  ];
  const byProject = Map.groupBy(
    rows.filter((row) => row.projectId !== null),
    (row) => groupKey(row.envKey, row.projectId ?? ""),
  );
  const loaded = envs
    .flatMap((env) => (env.projects ?? []).map((project) => ({ env, project })))
    .toSorted((left, right) => byProjectActivity(left.project, right.project));
  const groups = loaded.map(({ env, project }, index) => {
    const key = groupKey(env.key, project.project_id);
    const parts = split(byProject.get(key) ?? [], now);

    return {
      index,
      group: {
        key,
        envKey: env.key,
        envLabel: multi ? env.label : null,
        offline: env.status === "offline" || env.status === "unauthorized",
        project,
        ...parts,
      },
    };
  });
  const shown = groups.filter(({ index, group }) => index < limit || group.active.length > 0);
  const loadedKeys = new Set(groups.map(({ group }) => group.key));

  return {
    projects: shown.map(({ group }) => group),
    hiddenProjects: groups.length - shown.length,
    moreProjects: envs.some((env) => env.moreProjects),
    chats: split(
      rows.filter((row) => row.projectId === null),
      now,
    ),
    elsewhere: [...byProject]
      .filter(([key]) => !loadedKeys.has(key))
      .flatMap(([, list]) => list)
      .toSorted(byActivity),
    unreachable: envs
      .filter(
        (env) =>
          env.projects === null && (env.status === "offline" || env.status === "unauthorized"),
      )
      .map((env) => ({ key: env.key, label: env.label, status: env.status })),
  };
}
