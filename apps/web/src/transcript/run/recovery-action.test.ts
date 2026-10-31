import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/markhor-api.ts";
import { runRecoveryAction } from "./recovery-action.ts";

const OK: ApiResult<unknown> = { kind: "ok", status: 200, value: {} };

test("a refused action reports why", async () => {
  const outcome = await runRecoveryAction(() =>
    Promise.resolve({ kind: "unknown", reason: "offline" }),
  );

  assert.deepEqual(outcome, {
    kind: "failed",
    message: "No reply from this server. It may have gone through; check before trying again.",
  });
});

test("an accepted action is done and runs once", async () => {
  let calls = 0;
  const outcome = await runRecoveryAction(() => {
    calls += 1;
    return Promise.resolve(OK);
  });

  assert.deepEqual(outcome, { kind: "done" });
  assert.equal(calls, 1);
});
