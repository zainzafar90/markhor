import assert from "node:assert/strict";
import { test } from "node:test";

import type { BrowsePage } from "../contract/workspace/browse-contract.ts";
import {
  absolutePath,
  childPath,
  crumbs,
  listingMatches,
  mayEnterMatch,
  mergedEntries,
  readTypedPath,
} from "./browse-paging.ts";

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

const HOME = "/home/zain";

test("plain text filters the folder being shown", () => {
  assert.deepEqual(readTypedPath("pro", HOME, "code"), { kind: "at", path: "code", q: "pro" });
});

test("a tilde path walks from home and filters by its last part", () => {
  assert.deepEqual(readTypedPath("~/code/pro", HOME, ""), { kind: "at", path: "code", q: "pro" });
  assert.deepEqual(readTypedPath("~/code/", HOME, ""), { kind: "at", path: "code", q: "" });
  assert.deepEqual(readTypedPath("~", HOME, "code"), { kind: "at", path: "", q: "" });
});

test("an absolute path inside home works and one outside is refused", () => {
  assert.deepEqual(readTypedPath("/home/zain/code/a", HOME, ""), {
    kind: "at",
    path: "code",
    q: "a",
  });
  assert.deepEqual(readTypedPath("/etc/", HOME, ""), { kind: "outside" });
  assert.deepEqual(readTypedPath("/home/zainx/", HOME, ""), { kind: "outside" });
});

test("a relative path starts at the folder being shown", () => {
  assert.deepEqual(readTypedPath("api/sr", HOME, "code"), {
    kind: "at",
    path: "code/api",
    q: "sr",
  });
  assert.deepEqual(readTypedPath("../", HOME, "code/api"), { kind: "at", path: "code", q: "" });
  assert.deepEqual(readTypedPath("../../..", HOME, "code"), { kind: "outside" });
});

test("an absolute path waits for home to be known", () => {
  assert.deepEqual(readTypedPath("~/code/", null, ""), { kind: "waiting" });
  assert.deepEqual(readTypedPath("pro", null, ""), { kind: "at", path: "", q: "pro" });
});

test("Enter waits for the listing of what is typed now", () => {
  assert.equal(listingMatches("pro", "pro", false), true);
  assert.equal(listingMatches("pro ", "pro", false), true);
  assert.equal(listingMatches("proj", "pro", false), false);
  assert.equal(listingMatches("pro", "pro", true), false);
});

test("Enter acts only on a valid path whose listing loaded", () => {
  const at = { kind: "at" as const, path: "code", q: "" };

  assert.equal(mayEnterMatch("~/code/", "~/code/", at, "loaded"), true);
  assert.equal(mayEnterMatch("", "", null, "loaded"), true);
  assert.equal(mayEnterMatch("/etc/", "/etc/", { kind: "outside" }, "loaded"), false);
  assert.equal(mayEnterMatch("~/x", "~/x", { kind: "waiting" }, "loaded"), false);
  assert.equal(mayEnterMatch("~/code/", "~/code/", at, "failed"), false);
  assert.equal(mayEnterMatch("~/code/", "~/code/", at, "loading"), false);
  assert.equal(mayEnterMatch("~/code/a", "~/code/", at, "loaded"), false);
});
