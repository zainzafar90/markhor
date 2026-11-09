import assert from "node:assert/strict";
import { test } from "node:test";

import { hitRoot, openLinked, runOpen, type OpenContext } from "./project-search-open.ts";

const HIT = { key: "src/a.ts:12", path: "src/a.ts", line: 12, text: "x" };

function context() {
  const seen: string[] = [];
  const ctx: OpenContext = {
    root: "/p",
    openFile: (path, line) => seen.push(`viewer ${path}:${line}`),
    insert: (snippet) => seen.push(`insert ${snippet}`),
    openInEditor: async (ref) => {
      seen.push(`editor ${ref.path}:${ref.line}`);

      return "Copied the path.";
    },
  };

  return { seen, ctx };
}

test("Enter opens the viewer at the matching line", async () => {
  const { seen, ctx } = context();

  assert.equal(await runOpen("viewer", HIT, ctx), null);
  assert.deepEqual(seen, ["viewer src/a.ts:12"]);
});

test("insert adds path:line in code ticks and opens nothing", async () => {
  const { seen, ctx } = context();

  assert.equal(await runOpen("insert", HIT, ctx), null);
  assert.deepEqual(seen, ["insert `src/a.ts:12`"]);
});

test("insert of a reference hit waits for its folder instead of losing it", async () => {
  const { seen, ctx } = context();
  const hit = { ...HIT, rootId: "r1" };

  assert.match((await runOpen("insert", hit, { ...ctx, root: null })) ?? "", /Still loading/);
  assert.equal(await runOpen("insert", hit, { ...ctx, root: "/refs/lib" }), null);
  assert.deepEqual(seen, ["insert `/refs/lib/src/a.ts:12`"]);
});

test("the editor path hands the line to the editor and returns its message", async () => {
  const { seen, ctx } = context();

  assert.equal(await runOpen("editor", HIT, ctx), "Copied the path.");
  assert.deepEqual(seen, ["editor src/a.ts:12"]);
});

test("opening a link sends its path and line, or the top when it has none", () => {
  const seen: string[] = [];
  const openFile = (path: string, line: number | null): void => {
    seen.push(`${path}:${line}`);
  };

  openLinked({ path: "src/b.ts", line: 42, endLine: null, column: null }, openFile);
  openLinked({ path: "src/a.ts", line: null, endLine: null, column: null }, openFile);

  assert.deepEqual(seen, ["src/b.ts:42", "src/a.ts:null"]);
});

const loaded = (id: string): string | null => (id === "b" ? "/refs/b" : null);

test("a hit's root comes from its own folder, not the active row's", () => {
  assert.equal(hitRoot({ ...HIT, rootId: "b" }, "/p", loaded), "/refs/b");
  assert.equal(hitRoot({ ...HIT, rootId: "a" }, "/p", loaded), null);
  assert.equal(hitRoot(HIT, "/p", loaded), "/p");
});
