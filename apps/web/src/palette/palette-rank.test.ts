import assert from "node:assert/strict";
import { test } from "node:test";

import { recordUse, type FrecencyTable } from "./palette-frecency.ts";
import { paletteItem, type PaletteItem } from "./palette-item.ts";
import { rememberSections, type PaletteSources } from "./palette-model.ts";
import { fieldMatch, rankItems } from "./palette-rank.ts";

const NOW = Date.parse("2026-10-25T12:00:00Z");
const NONE = { frecency: new Map(), now: NOW };

function chat(title: string, detail: readonly string[] = []): PaletteItem {
  return paletteItem(`chat:e:${title}`, title, detail, {
    kind: "chat",
    envKey: "e",
    conversationId: title,
  });
}

const labels = (items: readonly PaletteItem[]): string[] => items.map((item) => item.label);

test("prefix beats word boundary beats substring", () => {
  assert.equal(fieldMatch("queue flake", "que"), 3);
  assert.equal(fieldMatch("fix queue", "que"), 2);
  assert.equal(fieldMatch("fix the-queue", "que"), 2);
  assert.equal(fieldMatch("antique", "que"), 1);
  assert.equal(fieldMatch("antique", "zzz"), 0);

  const ranked = rankItems(
    [chat("antique shop"), chat("fix queue"), chat("queue flake")],
    "que",
    NONE,
  );

  assert.deepEqual(labels(ranked), ["queue flake", "fix queue", "antique shop"]);
});

test("every word must match somewhere; the title outweighs project or branch", () => {
  const items = [
    chat("Deploy notes", ["markhor", "feat/queue"]),
    chat("Queue bug", ["other"]),
    chat("Unrelated", ["markhor"]),
  ];

  assert.deepEqual(labels(rankItems(items, "queue", NONE)), ["Queue bug", "Deploy notes"]);
  assert.deepEqual(labels(rankItems(items, "markhor queue", NONE)), ["Deploy notes"]);
});

test("frecency reorders equal matches but never beats a better match", () => {
  let table: FrecencyTable = new Map();

  for (let use = 0; use < 50; use += 1) {
    table = recordUse(table, "chat:e:antique queue", NOW);
  }

  table = recordUse(table, "chat:e:queue two", NOW);

  const items = [chat("antique queue"), chat("queue one"), chat("queue two")];
  const ranked = rankItems(items, "queue", { frecency: table, now: NOW });

  assert.deepEqual(labels(ranked), ["queue two", "queue one", "antique queue"]);
});

test("an empty query keeps the given order", () => {
  const items = [chat("b"), chat("a")];

  assert.deepEqual(labels(rankItems(items, "  ", NONE)), ["b", "a"]);
});

test("ranks ten thousand chats quickly", () => {
  const items = Array.from({ length: 10_000 }, (_, index) =>
    chat(`chat ${index} about the queue`, [`project ${index % 40}`, `feat/branch-${index}`]),
  );
  const started = performance.now();

  rankItems(items, "branch-99 queue", NONE, 12);

  assert.ok(performance.now() - started < 150, "ranking took too long");
});

test("moving the selection reuses ranked sections; only a new query reranks", () => {
  let reads = 0;
  const chats = Array.from({ length: 10_000 }, (_, index) => {
    const item = chat(`chat ${index} about the queue`);

    return {
      ...item,
      get search() {
        reads += 1;
        return item.search;
      },
    };
  });
  const sources: PaletteSources = {
    actions: [],
    chats,
    projects: [],
    settings: [],
    themes: [],
    hits: [],
    files: [],
    bookmarks: [],
  };
  const sectionsFor = rememberSections();
  const first = sectionsFor("root", "queue", sources, NONE);
  const ranked = reads;

  /* the palette reruns this per arrow key */
  for (let move = 0; move < 5; move += 1) {
    assert.equal(sectionsFor("root", "queue", sources, NONE), first);
  }

  assert.equal(reads, ranked);
  assert.notEqual(sectionsFor("root", "queue 9", sources, NONE), first);
  assert.ok(reads > ranked);
});

function action(label: string): PaletteItem {
  return paletteItem(`action:${label}`, label, [], { kind: "action", action: "new-project" });
}

test("an exact title match outranks partial matches, even well-used ones", () => {
  const items = [action("New chat in project…"), action("New project"), action("Project settings")];
  const table = recordUse(new Map(), "action:New chat in project…", NOW);

  assert.equal(
    labels(rankItems(items, "new project", { frecency: table, now: NOW }))[0],
    "New project",
  );
  assert.equal(labels(rankItems(items, "NEW  project ", NONE))[0], "New project");
  assert.deepEqual(labels(rankItems(items, "new", NONE)), ["New chat in project…", "New project"]);
});
