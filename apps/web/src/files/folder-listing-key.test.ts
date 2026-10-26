import assert from "node:assert/strict";
import { test } from "node:test";

import { staleKeys } from "../environments/env-invalidation.ts";
import { listingKey, listRequest } from "./folder-listing-key.ts";

test("the chat folder keeps the key the palette and links already share", () => {
  assert.deepEqual(listingKey("mac", "c1", null), ["env", "mac", "files", "c1"]);
});

test("a reference folder has a key of its own under the same family", () => {
  assert.deepEqual(listingKey("mac", "c1", "/refs/a"), ["env", "mac", "files", "c1", "/refs/a"]);
});

test("the first load may use the server cache, every reload after it skips it", () => {
  assert.deepEqual(listRequest(null, false), { rootId: null, fresh: false });
  assert.deepEqual(listRequest("/refs/a", true), { rootId: "/refs/a", fresh: true });
});

test("a finished run marks every listing of that environment stale", () => {
  const keys = staleKeys("mac", {
    environment_id: "e",
    journal_generation: 1,
    seq: 1,
    conversation_id: "c1",
    run_id: null,
    command_id: null,
    at: "2026-10-24T00:00:00Z",
    type: "run.ended",
    data: { status: "completed", error: null },
  });

  assert.ok(keys.some((key) => key.join("/") === "env/mac/files"));
});
