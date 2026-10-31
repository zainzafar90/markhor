import assert from "node:assert/strict";
import { test } from "node:test";

import { createDemoMockApi } from "../../mock/mock-demo.ts";
import { latestTurnTotals } from "../deck-changes-queries.ts";

test("the Done demo keeps its counts through the lightweight turn list", async () => {
  const api = createDemoMockApi({ perf: false, empty: false, projects: 2 });
  const chat = [...api.server.journal.conversations.values()].find(
    (row) => row.title === "Model picker polish",
  );

  assert.ok(chat);

  const result = await api.getTurnDiffs(chat.id);

  assert.equal(result.kind, "ok");

  if (result.kind === "ok") {
    assert.deepEqual(latestTurnTotals({ kind: "ok", turns: result.value.turns }), {
      files: 2,
      additions: 84,
      deletions: 21,
    });
  }
});
