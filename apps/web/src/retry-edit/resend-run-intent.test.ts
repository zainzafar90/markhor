import assert from "node:assert/strict";
import { test } from "node:test";

import { ENV, rig } from "./resend-run-rig.ts";
import { startResend } from "./resend-run.ts";
import type { Unsent } from "./resend-unsent-store.ts";

test("the request is stored with the edited text before the rewind is sent", async () => {
  const during: Array<Unsent | null> = [];
  const { deps } = rig({ during });

  await startResend(deps, "cmd:a", "my edit");

  assert.equal(during[0]?.text, "my edit");
  assert.equal(during[0]?.rewind?.block_id, "cmd:a");
});

test("a rewind whose reply is lost keeps the edit and its request for a retry", async () => {
  const { deps, unsent } = rig({ rewind: { kind: "unknown", reason: "network down" } });
  const started = await startResend(deps, "cmd:a", "my edit");
  const kept = unsent.read("c1");

  assert.equal(started.kind, "failed");
  assert.equal(kept?.text, "my edit");
  assert.equal(kept?.rewind?.block_id, "cmd:a");
});

test("a retry of the same turn reuses the stored rewind command id", async () => {
  const ids: string[] = [];
  const { deps } = rig({ rewind: { kind: "unknown", reason: "network down" }, ids });

  await startResend(deps, "cmd:a", "my edit");
  await startResend(deps, "cmd:a", "my edit");

  assert.equal(ids.length, 2);
  assert.equal(ids[0], ids[1]);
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

  assert.equal(unsent.read("c1"), null);
});
