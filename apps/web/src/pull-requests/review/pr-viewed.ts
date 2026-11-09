/* viewed marks reset when the head moves */
export function parseViewed(raw: string | null, head: string): Set<string> {
  if (raw === null) {
    return new Set();
  }

  try {
    const data: unknown = JSON.parse(raw);

    if (typeof data !== "object" || data === null || !("head" in data) || !("paths" in data)) {
      return new Set();
    }

    const { paths } = data;

    return data.head === head && Array.isArray(paths)
      ? new Set(paths.filter((path): path is string => typeof path === "string"))
      : new Set();
  } catch {
    return new Set();
  }
}

export function serializeViewed(head: string, paths: ReadonlySet<string>): string {
  return JSON.stringify({ head, paths: [...paths] });
}

export function viewedKey(projectId: string, number: number): string {
  return `markhor.pr-viewed.${projectId}.${number}`;
}

export function withViewed(paths: ReadonlySet<string>, path: string, on: boolean): Set<string> {
  const next = new Set(paths);

  if (on) {
    next.add(path);
  } else {
    next.delete(path);
  }

  return next;
}
