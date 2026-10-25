import assert from "node:assert/strict";
import { test } from "node:test";

import type { TurnSummary } from "../contract/turn-diff-contract.ts";
import {
  laterTurns,
  latestLabel,
  parseScope,
  parseThrough,
  resolveScope,
  scopeValue,
  throughValue,
} from "./diff-scope.ts";

function turn(number: number, state: TurnSummary["state"] = "ready"): TurnSummary {
  return {
    run_id: `01920000-0000-7000-8000-00000000a00${number}`,
    number,
    prompt: `turn ${number}`,
    state,
    reason: null,
    files: 1,
    added: 1,
    deleted: 0,
    skipped: 0,
    head_moved: null,
  };
}

const TURNS = [turn(1), turn(2), turn(3)];

test("all changes stays the working tree against the merge base", () => {
  assert.deepEqual(resolveScope({ kind: "all" }, TURNS), { kind: "all" });
});

test("latest turn follows the newest turn as new ones arrive", () => {
  const first = resolveScope({ kind: "latest" }, TURNS);
  const later = resolveScope({ kind: "latest" }, [...TURNS, turn(4)]);

  assert.equal(first.kind === "turn" && first.turn.number, 3);
  assert.equal(later.kind === "turn" && later.turn.number, 4);
});

test("a running turn reads the folder now, a finished one reads its end", () => {
  const live = resolveScope({ kind: "latest" }, [turn(1), turn(2, "running")]);
  const done = resolveScope({ kind: "latest" }, TURNS);

  assert.deepEqual(live.kind === "turn" && live.until, { kind: "now" });
  assert.deepEqual(done.kind === "turn" && done.until, { kind: "end" });
  assert.equal(latestLabel([turn(1), turn(2, "running")]), "So far");
  assert.equal(latestLabel(TURNS), "Latest turn");
});

test("a range names the later turn it runs through", () => {
  const range = resolveScope(
    { kind: "turn", runId: TURNS[0]?.run_id ?? "", through: { kind: "run", runId: "later" } },
    TURNS,
  );

  assert.deepEqual(range.kind === "turn" && range.until, { kind: "run", run_id: "later" });
});

test("a scope naming a turn the chat no longer lists resolves to none", () => {
  assert.deepEqual(
    resolveScope({ kind: "turn", runId: "gone", through: { kind: "same" } }, TURNS),
    { kind: "none" },
  );
  assert.deepEqual(resolveScope({ kind: "latest" }, []), { kind: "none" });
});

test("a range offers only finished turns after the first", () => {
  const withLive = [...TURNS, turn(4, "running")];

  assert.deepEqual(
    laterTurns(withLive, TURNS[0]?.run_id ?? "").map((later) => later.number),
    [2, 3],
  );
});

test("picker values round trip, and anything unknown falls back to all changes", () => {
  const scope = parseScope("turn:abc");

  assert.deepEqual(scope, { kind: "turn", runId: "abc", through: { kind: "same" } });
  assert.equal(scopeValue(scope), "turn:abc");
  assert.deepEqual(parseScope("latest"), { kind: "latest" });
  assert.deepEqual(parseScope("nonsense"), { kind: "all" });
  assert.deepEqual(parseThrough(throughValue({ kind: "run", runId: "x" })), {
    kind: "run",
    runId: "x",
  });
  assert.deepEqual(parseThrough("now"), { kind: "now" });
});
