import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import { resumeAfterRetry } from "./resend-resume.ts";

function api(result: ApiResult<{ environment_id: string }>) {
  const calls: string[] = [];

  return {
    calls,
    resumeQueue: (chat: string) => {
      calls.push(chat);

      return Promise.resolve(result);
    },
  };
}

test("a retry resumes its chat's queue", async () => {
  const fake = api({ kind: "ok", status: 200, value: { environment_id: "e" } });

  assert.equal(await resumeAfterRetry(fake, "c1", () => {}), null);
  assert.deepEqual(fake.calls, ["c1"]);
});

test("a refused resume is reported, and a 401 signs out", async () => {
  let signedOut = 0;
  const fake = api({
    kind: "rejected",
    status: 401,
    error: { environment_id: "e", error: "unauthorized", message: "no" },
    retryAfterMs: null,
  });
  const message = await resumeAfterRetry(fake, "c1", () => {
    signedOut += 1;
  });

  assert.equal(typeof message, "string");
  assert.equal(signedOut, 1);
});
