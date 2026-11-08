/* ported from T3 Code (MIT): apps/server/src/workspace/WorkspaceEntries.ts */
import type { BrowseEntry, BrowsePage } from "../contract/workspace/browse-contract.ts";

type Crumb = { label: string; path: string };

/* path is home-relative, "" being home */
export function childPath(path: string, name: string): string {
  return path === "" ? name : `${path}/${name}`;
}

export function absolutePath(home: string, path: string): string {
  return path === "" ? home : `${home}/${path}`;
}

export function crumbs(path: string): Crumb[] {
  const parts = path === "" ? [] : path.split("/");

  return [
    { label: "~", path: "" },
    ...parts.map((label, index) => ({ label, path: parts.slice(0, index + 1).join("/") })),
  ];
}

/* names repeating across pages would be a bug */
export function mergedEntries(pages: readonly BrowsePage[]): BrowseEntry[] {
  const seen = new Set<string>();
  const entries = pages
    .flatMap((page) => page.entries)
    .filter((entry) => {
      if (seen.has(entry.name)) {
        return false;
      }

      seen.add(entry.name);
      return true;
    });

  return [...entries.filter((entry) => entry.is_dir), ...entries.filter((entry) => !entry.is_dir)];
}

export function homeOf(pages: readonly BrowsePage[]): string | null {
  return pages[0]?.home ?? null;
}

/* path is home-relative */
export type TypedPath =
  | { kind: "at"; path: string; q: string }
  | { kind: "outside" }
  | { kind: "waiting" };

function startsAtHome(text: string): boolean {
  return text === "~" || text.startsWith("~/") || text.startsWith("/");
}

function homeRelative(text: string, home: string): string | null {
  if (text.startsWith("/")) {
    if (text === home) {
      return "";
    }

    return text.startsWith(`${home}/`) ? text.slice(home.length + 1) : null;
  }

  return text.slice(2);
}

function walk(from: string[], typed: string): string[] | null {
  const parts = [...from];

  for (const part of typed.split("/")) {
    if (part === "" || part === ".") {
      continue;
    }

    if (part === "..") {
      if (parts.pop() === undefined) {
        return null;
      }

      continue;
    }

    parts.push(part);
  }

  return parts;
}

/* trailing slash or bare ~ lists, no filter */
export function readTypedPath(text: string, home: string | null, shown: string): TypedPath {
  const rooted = startsAtHome(text);

  if (rooted && home === null) {
    return { kind: "waiting" };
  }

  const relative = rooted && home !== null ? homeRelative(text, home) : text;

  if (relative === null) {
    return { kind: "outside" };
  }

  const lists = text === "~" || text.endsWith("/") || (text + "/").endsWith("/../");
  const base = rooted ? [] : shown.split("/").filter((part) => part !== "");
  const tail = lists ? "" : (relative.split("/").at(-1) ?? "");
  const folders = lists ? relative : relative.slice(0, relative.length - tail.length);
  const parts = walk(base, folders);

  if (parts === null) {
    return { kind: "outside" };
  }

  return { kind: "at", path: parts.join("/"), q: tail };
}

/* debounce settled and read finished */
export function listingMatches(input: string, settled: string, loading: boolean): boolean {
  return input.trim() === settled && !loading;
}

export type Listing = "loading" | "failed" | "loaded";

export function listingOf(query: { isError: boolean; isSuccess: boolean }): Listing {
  if (query.isError) {
    return "failed";
  }

  return query.isSuccess ? "loaded" : "loading";
}

/* typed path must resolve and its own listing must have loaded */
export function mayEnterMatch(
  input: string,
  settled: string,
  typed: TypedPath | null,
  listing: Listing,
): boolean {
  const resolved = typed === null || typed.kind === "at";

  return resolved && listing === "loaded" && listingMatches(input, settled, false);
}
