import assert from "node:assert/strict";
import { test } from "node:test";

import type { DiffFile } from "../../contract/git/git-contract.ts";
import type { Block } from "../../contract/run/block-contract.ts";
import { SHOW_FILE_TOOL } from "../show-tool-output.ts";
import { artifactListOf, CHANGED_CAP, changeOf, type Change } from "./artifacts-changed-list.ts";

let counter = 0;

function base(): Pick<Block, "block_id" | "ordinal" | "command_id" | "run_id"> {
  counter += 1;

  return { block_id: `b${counter}`, ordinal: counter, command_id: null, run_id: null };
}

function user(text: string): Block {
  return { ...base(), kind: "user_text", text, status: "completed", recovery: null };
}

function tool(name: string, output: string | null, patch: Partial<Block> = {}): Block {
  return {
    ...base(),
    kind: "tool",
    tool_id: "t",
    name,
    input_preview: "{}",
    input_blob_id: null,
    is_error: false,
    output_preview: output,
    blob_id: null,
    ...patch,
  } as Block;
}

function show(path: string): Block {
  return tool(SHOW_FILE_TOOL, JSON.stringify({ files: [{ path, kind: "file", size: 3 }] }));
}

function edit(...paths: string[]): Block {
  const facts = { kind: "edit", target: paths[0] ?? null, added: 1, removed: 0, paths };

  return tool("Edit", "ok", { facts } as Partial<Block>);
}

function change(path: string, extra: Partial<Change> = {}): Change {
  return { path, status: "modified", additions: 2, deletions: 1, ...extra };
}

function changedPaths(blocks: Block[], changes: Change[]): string[] {
  return artifactListOf(blocks, changes).changed.map((entry) => entry.path);
}

test("no changes leaves the shown list alone", () => {
  const list = artifactListOf([show("a.md")], []);

  assert.deepEqual(list.changed, []);
  assert.equal(list.count, 1);
  assert.equal(list.more, 0);
});

test("created and edited files carry their counts", () => {
  const list = artifactListOf(
    [],
    [change("new.ts", { status: "added", additions: 84, deletions: 0 }), change("old.ts")],
  );

  assert.deepEqual(
    list.changed.map((entry) => [entry.name, entry.created, entry.additions, entry.deletions]),
    [
      ["new.ts", true, 84, 0],
      ["old.ts", false, 2, 1],
    ],
  );
});

test("a deleted file is not listed", () => {
  const list = artifactListOf([], [change("gone.ts", { status: "deleted" }), change("a.ts")]);

  assert.deepEqual(
    list.changed.map((entry) => entry.path),
    ["a.ts"],
  );
  assert.equal(list.count, 1);
});

test("a renamed file lists once under its new path as edited", () => {
  const list = artifactListOf([], [change("src/new.ts", { status: "renamed" })]);

  assert.equal(list.changed[0]?.created, false);
  assert.equal(list.changed[0]?.folder, "src");
});

test("a file in both groups appears once, under shown, marked edited", () => {
  const list = artifactListOf([show("a.md")], [change("a.md"), change("b.ts")]);

  assert.deepEqual(
    list.shown.map((entry) => [entry.path, entry.edited]),
    [["a.md", true]],
  );
  assert.deepEqual(
    list.changed.map((entry) => entry.path),
    ["b.ts"],
  );
  assert.equal(list.count, 2);
});

test("a shown file with no change is not marked edited", () => {
  assert.equal(artifactListOf([show("a.md")], [change("b.ts")]).shown[0]?.edited, false);
});

test("touched files come newest first, then the rest in diff order", () => {
  const blocks = [user("fix it"), edit("/work/b.ts"), edit("/work/a.ts"), edit("/work/b.ts")];

  assert.deepEqual(changedPaths(blocks, [change("a.ts"), change("c.ts"), change("b.ts")]), [
    "b.ts",
    "a.ts",
    "c.ts",
  ]);
});

test("an edit step ties the row to its turn and block", () => {
  const step = edit("/work/src/a.ts");
  const list = artifactListOf([user("Tidy the module\nplease"), step], [change("src/a.ts")]);

  assert.equal(list.changed[0]?.blockId, step.block_id);
  assert.equal(list.changed[0]?.from, "Tidy the module");
});

test("a changed file with no edit step has no turn", () => {
  const entry = artifactListOf([user("hi")], [change("a.ts")]).changed[0];

  assert.equal(entry?.blockId, null);
  assert.equal(entry?.from, null);
});

test("an edit outside the folder lists nothing", () => {
  assert.deepEqual(changedPaths([edit("/tmp/other.txt")], []), []);
  assert.deepEqual(changedPaths([edit("/tmp/other.txt")], [change("a.ts")]), ["a.ts"]);
});

test("a rewound or failed edit step does not order the list", () => {
  const rewound = { ...edit("/work/b.ts"), rewound: "9f1c4a52-0000-4000-8000-000000000000" };
  const failed = tool("Edit", "no", {
    is_error: true,
    facts: { kind: "edit", target: "/work/b.ts", added: null, removed: null },
  } as Partial<Block>);

  assert.deepEqual(
    changedPaths([edit("/work/a.ts"), rewound, failed], [change("b.ts"), change("a.ts")]),
    ["a.ts", "b.ts"],
  );
});

test("past the cap the rest are counted, not listed", () => {
  const many = Array.from({ length: CHANGED_CAP + 5 }, (_, index) => change(`f${index}.ts`));
  const list = artifactListOf([show("s.md")], many);

  assert.equal(list.changed.length, CHANGED_CAP);
  assert.equal(list.more, 5);
  assert.equal(list.count, CHANGED_CAP + 1);
});

test("a changed page is listed as a file, never shown", () => {
  const list = artifactListOf([], [change("site/index.html")]);

  assert.deepEqual(list.shown, []);
  assert.equal(list.changed[0]?.name, "index.html");
});

function file(patch: DiffFile["patch"]): DiffFile {
  return { path: "x.bin", old_path: null, status: "added", additions: 9, deletions: 0, patch };
}

test("binary and oversized files lose their counts", () => {
  assert.equal(changeOf(file({ kind: "binary" })).additions, null);
  assert.equal(changeOf(file({ kind: "too_large", bytes: 5 })).deletions, null);
  assert.equal(changeOf(file({ kind: "text", text: "+a" })).additions, 9);
});
