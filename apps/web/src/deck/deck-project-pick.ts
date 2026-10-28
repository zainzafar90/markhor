import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";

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

/* the open chat's project, when it has one */
export function focusPick(
  rows: readonly ChatRow[],
  options: readonly ProjectPick[],
  selected: string | null,
): ProjectPick | null {
  const row = rows.find((each) => each.id === selected);

  if (row === undefined || row.projectId === null) {
    return null;
  }

  return (
    options.find((each) => each.envKey === row.envKey && each.projectId === row.projectId) ?? null
  );
}

export function inProject(rows: readonly ChatRow[], pick: ProjectPick | null): ChatRow[] {
  if (pick === null) {
    return [...rows];
  }

  return rows.filter((row) => row.envKey === pick.envKey && row.projectId === pick.projectId);
}
