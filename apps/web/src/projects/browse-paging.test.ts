import assert from "node:assert/strict";
import { test } from "node:test";

import type { BrowsePage } from "../contract/workspace/browse-contract.ts";
import { absolutePath, childPath, crumbs, mergedEntries } from "./browse-paging.ts";

function page(names: string[], next: string | null): BrowsePage {
  return {
    environment_id: "01920000-0000-7000-8000-00000000e001",
    home: "/home/zain",
    path: "projects",
    entries: names.map((name) => ({
      name,
      is_dir: !name.includes("."),
      is_git_repo: name.startsWith("g"),
    })),
    next_cursor: next,
  };
}

test("paths follow the route table: relative browse, absolute choice", () => {
  assert.equal(childPath("", "projects"), "projects");
  assert.equal(childPath("projects", "site"), "projects/site");
  assert.equal(absolutePath("/home/zain", ""), "/home/zain");
  assert.equal(absolutePath("/home/zain", "projects/site"), "/home/zain/projects/site");
  assert.deepEqual(crumbs("projects/site"), [
    { label: "~", path: "" },
    { label: "projects", path: "projects" },
    { label: "site", path: "projects/site" },
  ]);
});

test("pages merge in order, folders before files, without repeats", () => {
  const entries = mergedEntries([
    page(["a", "notes.md", "gsite"], "c1"),
    page(["gsite", "z"], null),
  ]);

  assert.deepEqual(
    entries.map((entry) => entry.name),
    ["a", "gsite", "z", "notes.md"],
  );
  assert.equal(entries[1]?.is_git_repo, true);
});
