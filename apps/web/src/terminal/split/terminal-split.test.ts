import assert from "node:assert/strict";
import { test } from "node:test";

import type { TerminalInfo } from "../../contract/workspace/terminal-contract.ts";
import {
  isFreshPress,
  loadSplit,
  pickSplit,
  reconcileSplit,
  restorePrimary,
  restoreStep,
  runOnce,
  saveSplit,
} from "./terminal-split.ts";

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

test("a second split while one is pending is refused", async () => {
  const flag = { current: false };
  let runs = 0;
  const task = async (): Promise<void> => {
    runs += 1;
    await new Promise((resolve) => setTimeout(resolve, 5));
  };
  const [first, second] = await Promise.all([runOnce(flag, task), runOnce(flag, task)]);

  assert.deepEqual([first, second, runs], [true, false, 1]);
  assert.equal(await runOnce(flag, task), true);
});

test("a failed split frees the guard", async () => {
  const flag = { current: false };

  await assert.rejects(
    runOnce(flag, () => Promise.reject(new Error("x"))),
    /x/,
  );
  assert.equal(flag.current, false);
});

test("a held split key is not a fresh press", () => {
  assert.equal(isFreshPress({ repeat: false }), true);
  assert.equal(isFreshPress({ repeat: true }), false);
});

test("a saved split equal to the default primary moves the primary", () => {
  assert.equal(restorePrimary("a", "a", TABS), "b");
  assert.equal(restorePrimary("b", "a", TABS), null);
  assert.equal(restorePrimary("a", "a", [shell("a")]), null);
  assert.equal(restorePrimary("z", "z", TABS), null);
  assert.equal(restorePrimary(null, "a", TABS), null);
});

test("cached tabs wait for the fresh list before restoring", () => {
  const cached = restoreStep(false, "a", "a", [shell("a")]);
  const fresh = restoreStep(true, "a", "a", [shell("a"), shell("b")]);

  assert.deepEqual(cached, { consumed: false, primary: null });
  assert.deepEqual(fresh, { consumed: true, primary: "b" });
});
