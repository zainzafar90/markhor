import assert from "node:assert/strict";
import { test } from "node:test";

import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import { dotPaths, lastTurnRun, nextSeen, type SeenFiles } from "./file-tree-changed.ts";

const NONE: SeenFiles = { runId: null, paths: new Set() };

test("files the last turn changed carry a dot, and so do the folders above them", () => {
  const dots = dotPaths(["src/lib/a.ts", "README.md"], "run-1", NONE);

  assert.deepEqual([...dots].toSorted(), ["README.md", "src", "src/lib", "src/lib/a.ts"]);
});

test("opening a changed file takes its dot away but keeps the others", () => {
  const seen = nextSeen(NONE, "run-1", "src/a.ts");
  const dots = dotPaths(["src/a.ts", "src/b.ts"], "run-1", seen);

  assert.deepEqual([...dots].toSorted(), ["src", "src/b.ts"]);
});

test("a folder loses its dot when every changed file under it was opened", () => {
  const seen = nextSeen(nextSeen(NONE, "run-1", "src/a.ts"), "run-1", "src/b.ts");

  assert.equal(dotPaths(["src/a.ts", "src/b.ts"], "run-1", seen).size, 0);
});

test("opens from an older turn do not hide a file the newest turn changed again", () => {
  const old = nextSeen(NONE, "run-1", "src/a.ts");

  assert.equal(dotPaths(["src/a.ts"], "run-2", old).has("src/a.ts"), true);
});

test("a new turn starts with every file unseen", () => {
  const old = nextSeen(NONE, "run-1", "src/a.ts");
  const fresh = nextSeen(old, "run-2", "other.ts");

  assert.deepEqual([...fresh.paths], ["other.ts"]);
  assert.equal(dotPaths(["src/a.ts"], "run-2", fresh).has("src/a.ts"), true);
});

function turn(number: number, state: TurnSummary["state"]): TurnSummary {
  return {
    run_id: `run-${number}`,
    number,
    prompt: "p",
    state,
    reason: null,
    start_saved: true,
    files: 1,
    added: 1,
    deleted: 0,
    skipped: 0,
    head_moved: null,
  };
}

test("the last turn is the one with the highest number, not the last listed", () => {
  assert.equal(lastTurnRun([turn(3, "ready"), turn(1, "ready"), turn(2, "ready")]), "run-3");
});

test("a turn still running or not saved has no changed files to mark", () => {
  assert.equal(lastTurnRun([turn(1, "ready"), turn(2, "running")]), null);
  assert.equal(lastTurnRun([turn(1, "ready"), turn(2, "not_saved")]), null);
  assert.equal(lastTurnRun([]), null);
});
