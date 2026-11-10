import type { Project } from "../contract/workspace/project-contract.ts";
import type { EnvStatus } from "../environments/environment-status.ts";
import { pendingRows, summaryRows, type ChatRow, type EnvSnapshot } from "./sidebar-chat-rows.ts";
import type { RowCompare } from "../sidebar/sidebar-sort.ts";
import { settleAfterMs, settleDaysSetting } from "../sidebar/settle/sidebar-settle-settings.ts";
import { isSettled } from "./sidebar-rows.ts";
import type { CreationState } from "./use-conversation-creator.ts";

/* snoozed rows hide in their own fold */
export type SectionRows = { active: ChatRow[]; settled: ChatRow[]; snoozed: ChatRow[] };

export type ProjectGroup = SectionRows & {
  key: string;
  envKey: string;
  envLabel: string | null;
  offline: boolean;
  project: Project;
};

export type Unreachable = { key: string; label: string; status: EnvStatus };

export type SidebarGroups = {
  pinned: SectionRows;
  projects: ProjectGroup[];
  hiddenProjects: number;
  /* chats of projects the limit folds away */
  hiddenRows: ChatRow[];
  moreProjects: boolean;
  chats: SectionRows;
  elsewhere: Pick<SectionRows, "active" | "snoozed">;
  unreachable: Unreachable[];
};

function groupKey(envKey: string, projectId: string): string {
  return `${envKey}:${projectId}`;
}

function timeOf(at: string | null): number {
  return at === null ? Number.MAX_SAFE_INTEGER : Date.parse(at) || 0;
}

/* newest first; chats being created lead */
export function byActivity(left: ChatRow, right: ChatRow): number {
  return timeOf(right.lastActivityAt) - timeOf(left.lastActivityAt);
}

function byProjectActivity(left: Project, right: Project): number {
  return (
    timeOf(right.last_active_at) - timeOf(left.last_active_at) ||
    right.project_id.localeCompare(left.project_id)
  );
}

/* pinned rows never settle */
export function split(
  rows: readonly ChatRow[],
  now: number,
  compare: RowCompare = byActivity,
  settleAfter: number = settleAfterMs(settleDaysSetting.get()),
): SectionRows {
  const sorted = rows.toSorted(compare);
  const awake = sorted.filter((row) => !row.snoozed);
  const settles = (row: ChatRow): boolean => !row.pinned && isSettled(row, now, settleAfter);

  return {
    active: awake.filter((row) => !settles(row)),
    settled: awake.filter(settles),
    snoozed: sorted.filter((row) => row.snoozed),
  };
}

/* limit caps idle; busy, pinned always show */
export function sidebarGroups(
  envs: readonly EnvSnapshot[],
  pending: ReadonlyMap<string, CreationState>,
  now: number,
  limit: number,
  compare: RowCompare = byActivity,
  pinnedProjects: readonly string[] = [],
  settleAfter: number = settleAfterMs(settleDaysSetting.get()),
): SidebarGroups {
  const multi = envs.length > 1;
  const rows = [...pendingRows(envs, pending), ...envs.flatMap((env) => summaryRows(env, now))];
  const unpinned = rows.filter((row) => !row.pinned);
  const byProject = Map.groupBy(
    unpinned.filter((row) => row.projectId !== null),
    (row) => groupKey(row.envKey, row.projectId ?? ""),
  );
  const loaded = envs
    .flatMap((env) => (env.projects ?? []).map((project) => ({ env, project })))
    .toSorted((left, right) => byProjectActivity(left.project, right.project));
  const groups = loaded.map(({ env, project }, index) => {
    const key = groupKey(env.key, project.project_id);
    const parts = split(byProject.get(key) ?? [], now, compare, settleAfter);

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
  const shown = groups.filter(
    ({ index, group }) =>
      index < limit || group.active.length > 0 || pinnedProjects.includes(group.key),
  );
  const hidden = groups.filter((each) => !shown.includes(each));
  const loadedKeys = new Set(groups.map(({ group }) => group.key));
  const elsewhere = [...byProject]
    .filter(([key]) => !loadedKeys.has(key))
    .flatMap(([, list]) => list)
    .toSorted(compare);

  return {
    pinned: split(
      rows.filter((row) => row.pinned),
      now,
      compare,
      settleAfter,
    ),
    projects: shown.map(({ group }) => group),
    hiddenProjects: hidden.length,
    hiddenRows: hidden.flatMap(({ group }) => [
      ...group.active,
      ...group.settled,
      ...group.snoozed,
    ]),
    moreProjects: envs.some((env) => env.moreProjects),
    chats: split(
      unpinned.filter((row) => row.projectId === null),
      now,
      compare,
      settleAfter,
    ),
    elsewhere: {
      active: elsewhere.filter((row) => !row.snoozed),
      snoozed: elsewhere.filter((row) => row.snoozed),
    },
    unreachable: envs
      .filter(
        (env) =>
          env.projects === null && (env.status === "offline" || env.status === "unauthorized"),
      )
      .map((env) => ({ key: env.key, label: env.label, status: env.status })),
  };
}
