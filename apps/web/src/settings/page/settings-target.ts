export type ServerPick<S> =
  | { kind: "found"; server: S }
  | { kind: "unavailable" }
  | { kind: "none" };

/* a named server never falls back to another one */
export function pickServer<S extends { key: string }>(
  servers: readonly S[],
  picked: string | null,
  linked: string | null,
): ServerPick<S> {
  const wanted = picked ?? linked;
  const server = wanted === null ? servers[0] : servers.find((each) => each.key === wanted);

  if (server !== undefined) {
    return { kind: "found", server };
  }

  return wanted === null ? { kind: "none" } : { kind: "unavailable" };
}

export type ProjectPick<P> =
  | { kind: "found"; project: P }
  | { kind: "more" }
  | { kind: "unavailable" }
  | { kind: "none" };

/* a named project is looked for page by page, never swapped */
export function pickProject<P extends { project_id: string }>(
  projects: readonly P[],
  more: boolean,
  wanted: string | null,
): ProjectPick<P> {
  const project =
    wanted === null ? projects[0] : projects.find((each) => each.project_id === wanted);

  if (project !== undefined) {
    return { kind: "found", project };
  }

  if (wanted === null) {
    return { kind: "none" };
  }

  return more ? { kind: "more" } : { kind: "unavailable" };
}
