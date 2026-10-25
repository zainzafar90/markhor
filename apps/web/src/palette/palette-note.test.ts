import assert from "node:assert/strict";
import { test } from "node:test";

import type { SearchState } from "../search/search-client.ts";
import { paletteNote, projectsLoad, type NoteInput } from "./palette-note.ts";

const base: NoteInput = {
  menu: "root",
  query: "queue",
  empty: true,
  messages: { kind: "results", query: "queue", hits: [] },
  projects: { kind: "complete" },
  files: { kind: "idle" },
  bookmarks: { kind: "idle" },
};

const text = (change: Partial<NoteInput>): string | undefined =>
  paletteNote({ ...base, ...change })?.text;

test("a failed or invalid message search shows the failure, never nothing matches", () => {
  const failed: SearchState = { kind: "failed", query: "queue", message: "offline" };
  const invalid: SearchState = { kind: "invalid", query: "queue", message: "too long" };

  assert.equal(text({ messages: failed }), "Message search failed: offline");
  assert.equal(paletteNote({ ...base, messages: failed })?.retry, "messages");
  assert.equal(text({ messages: invalid }), "Can't search messages: too long");
});

test("nothing matches only after the search for this query answered", () => {
  assert.equal(text({}), "Nothing matches");
  assert.equal(text({ messages: { kind: "idle" } }), "Searching messages…");
  assert.equal(
    text({ messages: { kind: "results", query: "queu", hits: [] } }),
    "Searching messages…",
  );
  assert.equal(text({ menu: "theme", messages: { kind: "idle" } }), "Nothing matches");
});

test("project load failure, loading and partial lists are shown where projects are", () => {
  assert.equal(
    paletteNote({ ...base, projects: { kind: "failed", message: "down" } })?.retry,
    "projects",
  );
  assert.equal(text({ projects: { kind: "loading" } }), "Loading projects…");
  assert.equal(
    text({ projects: { kind: "partial", shown: 500 } }),
    "Nothing matches in the first 500 projects",
  );
  assert.equal(
    text({ empty: false, projects: { kind: "partial", shown: 500 } }),
    "Searched only the first 500 projects",
  );
  assert.equal(text({ query: "> new", projects: { kind: "loading" } }), "Nothing matches");
});

test("an answered search with local rows says only that messages missed", () => {
  assert.equal(text({ empty: false }), "No message matches");
  assert.equal(text({ empty: false, query: "" }), undefined);
});

test("project load: a failure wins, then pending, then a capped list", () => {
  const done = { data: { projects: [], more: false }, isPending: false, error: null };
  const capped = { data: { projects: [], more: true }, isPending: false, error: null };
  const pending = { isPending: true, error: null };

  assert.deepEqual(projectsLoad([done, { isPending: false, error: new Error("x") }]), {
    kind: "failed",
    message: "x",
  });
  assert.deepEqual(projectsLoad([done, pending]), { kind: "loading" });
  assert.deepEqual(projectsLoad([done, capped]), { kind: "partial", shown: 0 });
  assert.deepEqual(projectsLoad([done]), { kind: "complete" });
});
