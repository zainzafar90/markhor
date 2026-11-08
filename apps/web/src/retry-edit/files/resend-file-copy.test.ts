import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import type { AttachmentStatus } from "../../contract/workspace/attachment-contract.ts";
import { copyForResend, discardCopies } from "./resend-file-copy.ts";

const REFS = [
  { attachment_id: "a", name: "one.png" },
  { attachment_id: "b", name: "two.txt" },
];

function status(id: string): ApiResult<AttachmentStatus> {
  return {
    kind: "ok",
    status: 200,
    value: { attachment: { attachment_id: id } } as AttachmentStatus,
  };
}

function rig(failOn: string | null = null) {
  const removed: string[] = [];
  const api = {
    copyAttachment: async (id: string): Promise<ApiResult<AttachmentStatus>> =>
      id === failOn ? { kind: "unknown", reason: "timed out" } : status(`copy-of-${id}`),
    removeAttachment: async (id: string) => {
      removed.push(id);

      return { kind: "ok", status: 200, value: { environment_id: "e" } } as const;
    },
  };

  return { api, removed };
}

test("every file is copied in order and the copies are returned", async () => {
  const { api, removed } = rig();
  const result = await copyForResend(api, REFS, () => assert.fail("unexpected 401"));

  assert.deepEqual(result, { kind: "copied", ids: ["copy-of-a", "copy-of-b"] });
  assert.deepEqual(removed, []);
});

test("one failed copy stops the resend, names the file and removes the copies made", async () => {
  const { api, removed } = rig("b");
  const result = await copyForResend(api, REFS, () => assert.fail("unexpected 401"));

  assert.equal(result.kind, "failed");
  assert.match(result.kind === "failed" ? result.message : "", /two\.txt/);
  assert.deepEqual(removed, ["copy-of-a"]);
});

test("discarding copies removes each one", async () => {
  const { api, removed } = rig();

  await discardCopies(api, ["x", "y"]);

  assert.deepEqual(removed, ["x", "y"]);
});
