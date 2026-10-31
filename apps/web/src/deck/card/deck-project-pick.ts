import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";

export type ProjectPick = { envKey: string; projectId: string; name: string };

export function projectOptions(rows: readonly ChatRow[]): ProjectPick[] {
  const seen = new Map<string, ProjectPick>();

  for (const row of rows) {
    if (row.projectId !== null && !seen.has(`${row.envKey}:${row.projectId}`)) {
      seen.set(`${row.envKey}:${row.projectId}`, {
        envKey: row.envKey,
        projectId: row.projectId,
        name: row.projectName ?? "Project",
      });
    }
  }

  return [...seen.values()].toSorted((left, right) => left.name.localeCompare(right.name));
}

/* the picked project, else the open chat's, else the only one there is */
export function projectTarget(
  options: readonly ProjectPick[],
  pick: ProjectPick | null,
  current: ProjectPick | null,
): ProjectPick | null {
  if (pick !== null || current !== null) {
    return pick ?? current;
  }

  return options.length === 1 ? (options[0] ?? null) : null;
}

/* the option the open chat belongs to */
export function projectOfChat(
  options: readonly ProjectPick[],
  row: Pick<ChatRow, "envKey" | "projectId"> | undefined,
): ProjectPick | null {
  const found = options.find(
    (option) => option.envKey === row?.envKey && option.projectId === row.projectId,
  );

  return found ?? null;
}

export function inProject(rows: readonly ChatRow[], pick: ProjectPick | null): ChatRow[] {
  if (pick === null) {
    return [...rows];
  }

  return rows.filter((row) => row.envKey === pick.envKey && row.projectId === pick.projectId);
}
