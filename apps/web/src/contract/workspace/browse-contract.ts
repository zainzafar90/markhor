import { readExact, readUuid } from "../contract-reader.ts";

export type BrowseEntry = { name: string; is_dir: boolean; is_git_repo: boolean };

/* home is absolute; path is relative to it */
export type BrowsePage = {
  environment_id: string;
  home: string;
  path: string;
  entries: BrowseEntry[];
  next_cursor: string | null;
};

function readEntry(value: unknown, path: string): BrowseEntry {
  const entry = readExact(value, path, ["name", "is_dir", "is_git_repo"]);

  return {
    name: entry.str("name"),
    is_dir: entry.bool("is_dir"),
    is_git_repo: entry.bool("is_git_repo"),
  };
}

export function readBrowsePage(value: unknown): BrowsePage {
  const page = readExact(value, "browse", [
    "environment_id",
    "home",
    "path",
    "entries",
    "next_cursor",
  ]);

  return {
    environment_id: readUuid(page, "environment_id"),
    home: page.str("home"),
    path: page.str("path"),
    entries: page.list("entries").map((item, index) => readEntry(item, `browse.entries[${index}]`)),
    next_cursor: page.nullableStr("next_cursor"),
  };
}
