import assert from "node:assert/strict";
import { test } from "node:test";

import { ENV, rig } from "./resend-run-rig.ts";
import { startResend } from "./resend-run.ts";
import type { Unsent } from "./resend-unsent-store.ts";

const FAULT = {
  kind: "rejected",
  status: 500,
  error: { environment_id: ENV, error: "persistence_failed", message: "retry with the same id" },
  retryAfterMs: null,
} as const;

test("the request is stored with the edited text before the rewind is sent", async () => {
  const during: Array<readonly Unsent[]> = [];
  const { deps } = rig({ during });

  await startResend(deps, "cmd:a", "my edit");

  assert.equal(during[0]?.[0]?.text, "my edit");
  assert.equal(during[0]?.[0]?.rewind?.block_id, "cmd:a");
});

test("a rewind whose reply is lost keeps the edit and its request for a retry", async () => {
  const { deps, unsent } = rig({ rewind: { kind: "unknown", reason: "network down" } });
  const started = await startResend(deps, "cmd:a", "my edit");
  const kept = unsent.list("c1");

  assert.equal(started.kind, "failed");
  assert.equal(kept[0]?.text, "my edit");
  assert.equal(kept[0]?.rewind?.block_id, "cmd:a");
});

test("a server fault may still have run the rewind, so its record stays", async () => {
  const { deps, unsent } = rig({ rewind: FAULT });

  await startResend(deps, "cmd:a", "my edit");

  assert.equal(unsent.list("c1").length, 1);
});

test("a refused rewind leaves nothing stored", async () => {
  const { deps, unsent } = rig({
    rewind: {
      kind: "rejected",
      status: 409,
      error: { environment_id: ENV, error: "rewind_stale", message: "This chat changed." },
      retryAfterMs: null,
    },
  });

  await startResend(deps, "cmd:a", "my edit");

  assert.equal(unsent.list("c1").length, 0);
});

test("a finished resend leaves no record behind", async () => {
  const { deps, unsent, sent } = rig({});

  await startResend(deps, "cmd:a", "my edit");

  assert.deepEqual(sent, ["my edit"]);
  assert.equal(unsent.list("c1").length, 0);
});
