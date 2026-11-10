import assert from "node:assert/strict";
import { test } from "node:test";

import { teamsOrThrow } from "./pr-team-queries.ts";

test("an empty reply is data and a failure is an error", () => {
  const empty = { environment_id: "", org: "", teams: [] };

  assert.deepEqual(teamsOrThrow({ kind: "ok", status: 200, value: empty }), empty);
  assert.throws(() => teamsOrThrow({ kind: "unknown", reason: "timeout" }), /unknown/);
});
