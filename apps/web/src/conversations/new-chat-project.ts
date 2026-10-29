import { summaryRows, type ChatRow, type EnvSnapshot } from "./sidebar-chat-rows.ts";
import type { CreationState } from "./use-conversation-creator.ts";

export type NewChatPlace = { envKey: string; projectId: string | null };

function activityOf(row: ChatRow): number {
  return row.lastActivityAt === null ? 0 : Date.parse(row.lastActivityAt) || 0;
}

function placeOf(row: ChatRow): NewChatPlace {
  return { envKey: row.envKey, projectId: row.projectId };
}

export function newChatPlace(
  rows: readonly ChatRow[],
  creations: ReadonlyMap<string, CreationState>,
  selected: string | null,
  fallbackEnvKey: string,
): NewChatPlace {
  const open = rows.find((row) => row.id === selected);

  if (open !== undefined) {
    return placeOf(open);
  }

  const creating = selected === null ? undefined : creations.get(selected);

  if (creating !== undefined) {
    return { envKey: creating.envKey, projectId: creating.projectId };
  }

  const recent = rows.toSorted((left, right) => activityOf(right) - activityOf(left))[0];

  return recent === undefined ? { envKey: fallbackEnvKey, projectId: null } : placeOf(recent);
}

export function envRows(envs: readonly EnvSnapshot[], now: number): ChatRow[] {
  return envs.flatMap((env) => summaryRows(env, now));
}
