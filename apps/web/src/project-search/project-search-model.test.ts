import assert from "node:assert/strict";
import { test } from "node:test";

import type { ProjectSearchResults } from "../contract/workspace/project-search-contract.ts";
import { EMPTY_INPUT } from "./project-search-queries.ts";
import {
  flatHits,
  folderLabel,
  insertSnippet,
  resultsNote,
  statusNote,
  whereLabel,
} from "./project-search-model.ts";
import type { SearchView } from "./project-search-store.ts";

function results(over: Partial<ProjectSearchResults> = {}): ProjectSearchResults {
  return {
    environment_id: "01920000-0000-7000-8000-00000000e001",
    root: "/home/zain/projects/markhor",
    query: "go",
    files: [
      {
        path: "a.ts",
        hits: [
          { line: 2, text: "go" },
          { line: 9, text: "go go" },
        ],
        more: 12,
        more_capped: false,
      },
      { path: "b/c.ts", hits: [{ line: 1, text: "go" }], more: 0, more_capped: false },
    ],
    capped: false,
    partial: false,
    indexing: false,
    ...over,
  };
}

function view(over: Partial<SearchView> = {}): SearchView {
  return {
    input: { ...EMPTY_INPUT, raw: "go" },
    status: { kind: "ready" },
    results: results(),
    ...over,
  };
}

test("hits are listed flat in file order with a key that is unique per line", () => {
  const hits = flatHits(results());

  assert.deepEqual(
    hits.map((hit) => `${hit.path}:${hit.line}`),
    ["a.ts:2", "a.ts:9", "b/c.ts:1"],
  );
  assert.equal(new Set(hits.map((hit) => hit.key)).size, 3);
  assert.deepEqual(flatHits(null), []);
});

test("the count includes matches a file does not list", () => {
  assert.equal(resultsNote(results()), "15 results in 2 files");
  assert.equal(resultsNote(results({ files: [] })), "");
});

test("a file at the per-file count makes the total a floor and the extra line says so", () => {
  const floor = results({
    files: [{ path: "a.ts", hits: [{ line: 1, text: "go" }], more: 199, more_capped: true }],
  });

  assert.equal(resultsNote(floor), "200+ results in 1 file");
  assert.equal(resultsNote(results()), "15 results in 2 files");
});

test("a file at the per-file count makes the total a floor and the extra line says so", () => {
  const floor = results({
    files: [{ path: "a.ts", hits: [{ line: 1, text: "go" }], more: 199, more_capped: true }],
  });

  assert.equal(resultsNote(floor), "200+ results in 1 file");
  assert.equal(resultsNote(results()), "15 results in 2 files");
});

test("a capped answer says refine the search and a partial one says it stopped early", () => {
  assert.equal(
    resultsNote(
      results({
        capped: true,
        files: [
          {
            path: "a",
            hits: Array.from({ length: 500 }, (_, n) => ({ line: n + 1, text: "x" })),
            more: 0,
            more_capped: false,
          },
        ],
      }),
    ),
    "500+ results, refine the search",
  );
  assert.match(resultsNote(results({ partial: true })), /stopped early/);
});

test("the folder label names the folder and the machine", () => {
  assert.equal(folderLabel("/home/zain/projects/markhor", "vps"), "markhor on vps");
  assert.equal(folderLabel("/home/zain/projects/markhor/", "Mac"), "markhor on Mac");
  assert.equal(folderLabel("/", "vps"), "/ on vps");
});

test("the where label quietly adds indexing only while the folder is being indexed", () => {
  assert.equal(whereLabel(null, "vps"), "vps");
  assert.equal(whereLabel(results(), "vps"), "markhor on vps");
  assert.equal(whereLabel(results(), "vps", "markhor · fix-x"), "markhor · fix-x on vps");
  assert.equal(whereLabel(results({ indexing: true }), "vps"), "markhor on vps · indexing");
});

test("the insert snippet is path:line in code ticks", () => {
  assert.equal(
    insertSnippet({ key: "k", path: "src/a.ts", line: 12, text: "x" }, "/p"),
    "`src/a.ts:12`",
  );
});

test("a reference hit inserts its absolute path so the folder is not lost", () => {
  const hit = { key: "k", path: "README.md", line: 12, text: "x", rootId: "r1" };

  assert.equal(insertSnippet(hit, "/refs/lib/"), "`/refs/lib/README.md:12`");
  assert.equal(insertSnippet(hit, null), null);
});

test("the note says nothing while a fast search runs and searching only when slow", () => {
  assert.equal(
    statusNote(view({ status: { kind: "searching", slow: false } }))?.text,
    resultsNote(results()),
  );
  assert.equal(statusNote(view({ status: { kind: "searching", slow: true } }))?.text, "Searching…");
  assert.equal(statusNote(view({ status: { kind: "waiting" } }))?.text, resultsNote(results()));
});

test("no match, a refusal and an offline answer each have their own words", () => {
  assert.match(statusNote(view({ results: results({ files: [] }) }))?.text ?? "", /No matches/);
  assert.equal(
    statusNote(view({ status: { kind: "rejected", message: "bad regex" } }))?.text,
    "bad regex",
  );

  const offline = statusNote(view({ status: { kind: "offline", message: "Not connected." } }));

  assert.equal(offline?.text, "Not connected.");
  assert.equal(offline?.retry, true);
  assert.match(statusNote(view({ status: { kind: "idle" }, results: null }))?.text ?? "", /Search/);
});

test("an empty search that stopped early offers a retry instead of no matches", () => {
  const note = statusNote(view({ results: results({ files: [], partial: true }) }));

  assert.match(note?.text ?? "", /interrupted/);
  assert.equal(note?.retry, true);
  assert.equal(note?.error, false);
});

test("a reference folder's hit carries its root and never clashes with the chat folder's", () => {
  const same = { path: "a.ts", hits: [{ line: 2, text: "go" }], more: 0, more_capped: false };
  const hits = flatHits(
    results({ files: [same, { ...same, root_id: "/home/zain/notes" }], capped: false }),
  );

  assert.equal(hits[0]?.rootId, undefined);
  assert.equal(hits[1]?.rootId, "/home/zain/notes");
  assert.equal(new Set(hits.map((hit) => hit.key)).size, 2);
});
