import type { BrowseEntry, BrowsePage } from "../contract/workspace/browse-contract.ts";

export type Crumb = { label: string; path: string };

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

/* folders first; names repeat across pages only by bug */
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
