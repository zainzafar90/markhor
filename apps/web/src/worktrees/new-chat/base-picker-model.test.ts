import assert from "node:assert/strict";
import { test } from "node:test";

import type { BaseCandidate, BaseList } from "../../contract/git/worktree-base-contract.ts";
import { baseNote, baseSections, initialBase } from "./base-picker-model.ts";

function base(name: string, kind: "local" | "remote", flags: Partial<BaseCandidate> = {}) {
  return { name, kind, commit: "abc", current: false, is_default: false, ...flags };
}

const list: BaseList = {
  environment_id: "e",
  current: "feature/login",
  default_branch: "main",
  detached: false,
  bases: [
    base("feature/login", "local", { current: true }),
    base("main", "local", { is_default: true }),
    base("origin/main", "remote", { is_default: true }),
    base("origin/release", "remote"),
  ],
};

test("the current branch is the default base", () => {
  assert.equal(initialBase(list), "feature/login");
  assert.equal(initialBase({ ...list, current: null, detached: true }), "main");
});

test("the default branch is a shortcut, remotes stay apart", () => {
  const sections = baseSections(list, "");

  assert.deepEqual(
    sections.map((section) => [section.id, section.rows.map((row) => row.name)]),
    [
      ["shortcut", ["main"]],
      ["local", ["feature/login"]],
      ["remote", ["origin/main", "origin/release"]],
    ],
  );
});

test("search filters every section and drops empty ones", () => {
  const sections = baseSections(list, " REL ");

  assert.deepEqual(
    sections.map((section) => section.id),
    ["remote"],
  );
  assert.deepEqual(baseSections(list, "zzz"), []);
});

test("a detached head explains why a pick is needed", () => {
  assert.equal(baseNote(list), null);
  assert.match(baseNote({ ...list, detached: true }) ?? "", /detached/);
});
