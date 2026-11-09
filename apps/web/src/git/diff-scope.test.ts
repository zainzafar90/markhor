import assert from "node:assert/strict";
import { test } from "node:test";

import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import {
  chatSpan,
  laterTurns,
  latestLabel,
  parseScope,
  parseThrough,
  resolveScope,
  scopeValue,
  shownTurns,
  throughValue,
  visibleScope,
} from "./diff-scope.ts";

function turn(
  number: number,
  state: TurnSummary["state"] = "ready",
  startSaved = state !== "not_saved" && state !== "dropped",
): TurnSummary {
  return {
    run_id: `01920000-0000-7000-8000-00000000a00${number}`,
    number,
    prompt: `turn ${number}`,
    state,
    reason: null,
    start_saved: startSaved,
    files: 1,
    added: 1,
    deleted: 0,
    skipped: 0,
    head_moved: null,
  };
}

const TURNS = [turn(1), turn(2), turn(3)];

test("a cached latest turn and chat span exclude locally hidden runs", () => {
  const visible = shownTurns(TURNS, new Set([TURNS[2]?.run_id ?? ""]));
  const latest = resolveScope({ kind: "latest" }, visible);
  const chat = resolveScope({ kind: "chat" }, visible);

  assert.equal(latest.kind === "turn" && latest.turn.number, 2);
  assert.equal(chat.kind === "turn" && chat.chat?.endsAt, 2);
});

test("rewinding every turn resets the picker to all changes so it remains usable", () => {
  assert.deepEqual(visibleScope({ kind: "turn", runId: "hidden", through: { kind: "same" } }, []), {
    kind: "all",
  });
  assert.deepEqual(visibleScope({ kind: "latest" }, []), { kind: "all" });
});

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

test("this chat starts at the first turn and reads to now while a turn runs", () => {
  const live = resolveScope({ kind: "chat" }, [turn(1), turn(2, "running")]);

  assert.equal(live.kind === "turn" && live.turn.number, 1);
  assert.deepEqual(live.kind === "turn" && live.until, { kind: "now" });
  assert.equal(live.kind === "turn" && live.chat?.endsAt, null);
});

test("an idle chat stops at the end of its newest finished turn, a stored tree", () => {
  const idle = resolveScope({ kind: "chat" }, TURNS);

  assert.deepEqual(idle.kind === "turn" && idle.until, { kind: "run", run_id: TURNS[2]?.run_id });
  assert.equal(idle.kind === "turn" && idle.chat?.endsAt, 3);
});

test("a chat of one finished turn is just that turn's end", () => {
  const single = resolveScope({ kind: "chat" }, [turn(1)]);

  assert.deepEqual(single.kind === "turn" && single.until, { kind: "end" });
});

test("this chat starts at the first turn that kept a start, not at a pruned one", () => {
  const pruned = resolveScope({ kind: "chat" }, [turn(1, "dropped"), turn(2), turn(3)]);

  assert.equal(pruned.kind === "turn" && pruned.turn.number, 2);
});

test("an idle chat whose newest turn has no end reads to now instead", () => {
  const crashed = resolveScope({ kind: "chat" }, [turn(1), turn(2, "unfinished")]);

  assert.deepEqual(crashed.kind === "turn" && crashed.until, { kind: "now" });
});

test("a turn whose end failed after its start saved still anchors this chat", () => {
  const failed = resolveScope({ kind: "chat" }, [turn(1, "not_saved", true), turn(2)]);

  assert.equal(failed.kind === "turn" && failed.turn.number, 1);
});

test("this chat is not offered when no turn kept a start", () => {
  assert.equal(chatSpan([turn(1, "not_saved"), turn(2, "dropped")]), null);
  assert.equal(chatSpan([]), null);
  assert.deepEqual(resolveScope({ kind: "chat" }, []), { kind: "none" });
});

test("picker values round trip, and anything unknown falls back to all changes", () => {
  const scope = parseScope("turn:abc");

  assert.deepEqual(scope, { kind: "turn", runId: "abc", through: { kind: "same" } });
  assert.equal(scopeValue(scope), "turn:abc");
  assert.deepEqual(parseScope("latest"), { kind: "latest" });
  assert.deepEqual(parseScope(scopeValue({ kind: "chat" })), { kind: "chat" });
  assert.deepEqual(parseScope("nonsense"), { kind: "all" });
  assert.deepEqual(parseThrough(throughValue({ kind: "run", runId: "x" })), {
    kind: "run",
    runId: "x",
  });
  assert.deepEqual(parseThrough("now"), { kind: "now" });
});
