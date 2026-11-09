import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { staleKeys } from "../environments/env-invalidation.ts";
import { deckChangesQuery, latestTurnTotals } from "./deck-changes-queries.ts";

const turn: TurnSummary = {
  run_id: "r",
  number: 1,
  prompt: "change",
  state: "ready",
  reason: null,
  start_saved: true,
  files: 2,
  added: 84,
  deleted: 21,
  skipped: 0,
  head_moved: null,
};

test("Done counts use the latest saved turn totals and never request patches", async () => {
  const client = new QueryClient();
  let reads = 0;
  const source = {
    environment: { key: "mac" },
    reportUnauthorized() {},
    api: {
      getTurnDiffs: async (id: string) => {
        assert.equal(id, "chat");
        reads += 1;

        return {
          kind: "ok" as const,
          status: 200,
          value: { environment_id: "e", conversation_id: id, turns: [turn] },
        };
      },
    },
  };

  try {
    const options = deckChangesQuery(source, "chat");
    const load = await client.fetchQuery(options);

    assert.deepEqual(latestTurnTotals(load), { files: 2, additions: 84, deletions: 21 });
    await client.fetchQuery(options);
    assert.equal(reads, 1);

    const body: MarkhorEvent = {
      environment_id: "e",
      journal_generation: 1,
      seq: 1,
      conversation_id: "other",
      run_id: "r",
      command_id: null,
      at: "2026-10-29T00:00:00Z",
      type: "run.ended",
      data: { status: "completed", error: null },
    };

    await Promise.all(
      staleKeys("mac", body).map((queryKey) => client.invalidateQueries({ queryKey })),
    );
    await client.fetchQuery(options);
    assert.equal(reads, 1);

    await Promise.all(
      staleKeys("mac", { ...body, conversation_id: "chat" }).map((queryKey) =>
        client.invalidateQueries({ queryKey }),
      ),
    );
    await client.fetchQuery(options);
    assert.equal(reads, 2);
  } finally {
    client.clear();
  }
});

test("unknown or empty latest turns never borrow older Done counts", () => {
  assert.equal(latestTurnTotals({ kind: "ok", turns: [] }), null);
  assert.equal(
    latestTurnTotals({ kind: "ok", turns: [turn, { ...turn, number: 2, state: "not_saved" }] }),
    null,
  );
  assert.equal(latestTurnTotals({ kind: "ok", turns: [{ ...turn, added: 0, deleted: 0 }] }), null);
  assert.deepEqual(
    latestTurnTotals({ kind: "ok", turns: [{ ...turn, number: 2, added: 3 }, turn] }),
    { files: 2, additions: 3, deletions: 21 },
  );
});

test("Done counts recover on remount after a transient failure", async () => {
  const client = new QueryClient();
  let reads = 0;
  const source = {
    environment: { key: "mac" },
    reportUnauthorized() {},
    api: {
      getTurnDiffs: async () => {
        reads += 1;

        if (reads === 1) {
          return { kind: "unknown" as const, reason: "offline" };
        }

        return {
          kind: "ok" as const,
          status: 200,
          value: { environment_id: "e", conversation_id: "chat", turns: [turn] },
        };
      },
    },
  };

  try {
    const options = deckChangesQuery(source, "chat");

    assert.equal((await client.fetchQuery(options)).kind, "failed");
    assert.deepEqual(latestTurnTotals(await client.fetchQuery(options)), {
      files: 2,
      additions: 84,
      deletions: 21,
    });
    assert.equal(reads, 2);
    await client.fetchQuery(options);
    assert.equal(reads, 2);
  } finally {
    client.clear();
  }
});
