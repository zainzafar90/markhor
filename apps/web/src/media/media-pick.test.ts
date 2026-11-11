import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import type { MediaLinked } from "./media-api.ts";
import { pickMedia } from "./media-pick.ts";

const BLOB = new Blob(["abc"]);
const linked: MediaLinked = { url: "/v1/media-links/x", size: 3 };

function counted<T>(result: ApiResult<T>): {
  run: () => Promise<ApiResult<T>>;
  calls: () => number;
} {
  let calls = 0;

  return {
    run: async () => {
      calls += 1;

      return result;
    },
    calls: () => calls,
  };
}

test("a minted link is the src and nothing is downloaded", async () => {
  const link = counted<MediaLinked>({ kind: "ok", status: 200, value: linked });
  const read = counted<Blob>({ kind: "ok", status: 200, value: BLOB });

  assert.deepEqual(await pickMedia(link.run, read.run, "a.mp3"), { kind: "link", value: linked });
  assert.equal(read.calls(), 0);
});

test("an older server without links falls back to the whole download", async () => {
  const link = counted<MediaLinked>({
    kind: "rejected",
    status: 404,
    error: { environment_id: null, error: "not_found", message: "no such route" },
    retryAfterMs: null,
  });
  const read = counted<Blob>({ kind: "ok", status: 200, value: BLOB });

  assert.deepEqual(await pickMedia(link.run, read.run, "a.mp3"), { kind: "blob", value: BLOB });
  assert.deepEqual(await pickMedia(null, read.run, "a.mp3"), { kind: "blob", value: BLOB });
  assert.equal(link.calls(), 1);
});

test("when both fail the download's failure is shown", async () => {
  const read = counted<Blob>({ kind: "unknown", reason: "offline" });
  const picked = await pickMedia(null, read.run, "a.mp3");

  assert.equal(picked.kind, "failed");
});
