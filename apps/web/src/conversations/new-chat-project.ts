import { summaryRows, type ChatRow, type EnvSnapshot } from "./sidebar-chat-rows.ts";

export type NewChatProject = { envKey: string; projectId: string };

function activityOf(row: ChatRow): number {
  return row.lastActivityAt === null ? 0 : Date.parse(row.lastActivityAt) || 0;
}

function placeOf(row: ChatRow): NewChatProject | null {
  return row.projectId === null ? null : { envKey: row.envKey, projectId: row.projectId };
}

export function newChatPlace(
  envs: readonly EnvSnapshot[],
  now: number,
  selected: string | null,
  fallbackEnvKey: string,
): { envKey: string; projectId: string | null } {
  const rows = envs.flatMap((env) => summaryRows(env, now));
  const project = newChatProject(rows, selected);

  return { envKey: project?.envKey ?? fallbackEnvKey, projectId: project?.projectId ?? null };
}

/* the open chat's project, else the most recently used one */
export function newChatProject(
  rows: readonly ChatRow[],
  selected: string | null,
): NewChatProject | null {
  const open = rows.find((row) => row.id === selected);
  const fromOpen = open === undefined ? null : placeOf(open);

  if (fromOpen !== null) {
    return fromOpen;
  }

  const recent = rows
    .filter((row) => row.projectId !== null)
    .toSorted((left, right) => activityOf(right) - activityOf(left))[0];

  return recent === undefined ? null : placeOf(recent);
}
