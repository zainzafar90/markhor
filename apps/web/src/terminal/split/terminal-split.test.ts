import assert from "node:assert/strict";
import { test } from "node:test";

import type { TerminalInfo } from "../../contract/workspace/terminal-contract.ts";
import { loadSplit, pickSplit, reconcileSplit, saveSplit } from "./terminal-split.ts";

function shell(id: string, ended: TerminalInfo["ended"] = null): TerminalInfo {
  return { terminal_id: id, ended } as TerminalInfo;
}

const TABS = [shell("a"), shell("b"), shell("c")];

test("split picks the first other live shell", () => {
  assert.equal(pickSplit(TABS, "a"), "b");
  assert.equal(pickSplit(TABS, "b"), "a");
});

test("split skips ended shells and finds none when alone", () => {
  const ended = { exit_code: 0 } as unknown as TerminalInfo["ended"];

  assert.equal(pickSplit([shell("a"), shell("b", ended)], "a"), null);
  assert.equal(pickSplit([shell("a")], "a"), null);
});

test("a shown shell that closes drops back to one pane", () => {
  assert.equal(reconcileSplit("b", "a", TABS), "b");
  assert.equal(reconcileSplit("b", "a", [shell("a")]), null);
});

test("selecting the split shell as active leaves one pane", () => {
  assert.equal(reconcileSplit("b", "b", TABS), null);
  assert.equal(reconcileSplit(null, "a", TABS), null);
});

test("the split shell is saved per chat and cleared on one pane", () => {
  const data = new Map<string, string>();
  const storage = {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
    removeItem: (key: string) => void data.delete(key),
  };

  saveSplit(storage, "c1", "b");
  assert.equal(loadSplit(storage, "c1"), "b");
  assert.equal(loadSplit(storage, "c2"), null);
  saveSplit(storage, "c1", null);
  assert.equal(loadSplit(storage, "c1"), null);
  assert.equal(loadSplit(null, "c1"), null);
});
