import type { BrowsePage } from "../../contract/workspace/browse-contract.ts";
import type { ApiResult } from "../../api/markhor-api.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";

export type MockPageQuery = { q: string; cursor: string | null; limit: number | null };

const BROWSE_DEFAULT = 200;
const BROWSE_MAX = 500;

export function encodeCursor(offset: number): string {
  return btoa(`o:${offset}`);
}

/* null means the cursor is bad */
export function decodeCursor(cursor: string | null): number | null {
  if (cursor === null) {
    return 0;
  }

  try {
    const match = /^o:(\d+)$/.exec(atob(cursor));

    return match ? Number(match[1]) : null;
  } catch {
    return null;
  }
}

export type PageWindow = { start: number; limit: number };

export function pageWindow(
  journal: MockJournal,
  query: MockPageQuery,
  defaults: { limit: number; max: number },
): PageWindow | ApiResult<never> {
  const start = decodeCursor(query.cursor);
  const limit = query.limit ?? defaults.limit;

  if (start === null) {
    return rejection(journal, "invalid", "bad cursor");
  }

  if (limit < 1 || limit > defaults.max) {
    return rejection(journal, "invalid", `limit must be 1 to ${defaults.max}`);
  }

  return { start, limit };
}

export function nextCursor(window: PageWindow, total: number): string | null {
  const end = window.start + window.limit;

  return end < total ? encodeCursor(end) : null;
}

function pathProblem(path: string): string | null {
  if (path.startsWith("/")) {
    return "path must be relative to home";
  }

  return path.split("/").includes("..") ? "path must not contain .." : null;
}

/* one directory read; dot names skipped */
export function browseMock(
  journal: MockJournal,
  path: string,
  query: MockPageQuery,
): ApiResult<BrowsePage> {
  const { workspace } = journal;
  const relative = path.replace(/\/+$/, "");
  const problem = pathProblem(relative);

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  const children = workspace.dirs.get(relative);

  if (children === undefined) {
    return rejection(journal, "path_not_found", `no folder at ~/${relative}`);
  }

  const window = pageWindow(journal, query, { limit: BROWSE_DEFAULT, max: BROWSE_MAX });

  if ("kind" in window) {
    return window;
  }

  const needle = query.q.toLowerCase();
  const entries = children
    .filter((entry) => !entry.name.startsWith("."))
    .filter((entry) => entry.name.toLowerCase().includes(needle))
    .toSorted((left, right) => left.name.toLowerCase().localeCompare(right.name.toLowerCase()));

  return ok(200, {
    environment_id: journal.environmentId,
    home: workspace.home,
    path: relative,
    entries: entries.slice(window.start, window.start + window.limit),
    next_cursor: nextCursor(window, entries.length),
  });
}
