import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import type {
  AttachmentRef,
  AttachmentStatus,
} from "../../contract/workspace/attachment-contract.ts";
import { restoreFiles } from "./resend-unsent-restore.ts";

function ref(id: string): AttachmentRef {
  return {
    attachment_id: id,
    name: `${id}.png`,
    mime: "image/png",
    kind: "image",
    size: 1,
    width: null,
    height: null,
    thumbnail: false,
  };
}

function rig(missing: string | null = null) {
  const adopted: string[][] = [];
  const api = {
    attachmentStatus: async (id: string): Promise<ApiResult<AttachmentStatus>> =>
      id === missing
        ? { kind: "unknown", reason: "offline" }
        : {
            kind: "ok",
            status: 200,
            value: { attachment: ref(id), received: 1, state: "ready" } as AttachmentStatus,
          },
  };
  const staging = {
    adopt: (_chat: string, refs: readonly AttachmentRef[]) => {
      adopted.push(refs.map((each) => each.attachment_id));

      return { kind: "saved" as const };
    },
  };

  return { api, staging, adopted };
}

test("every kept file is adopted into the composer staging", async () => {
  const { api, staging, adopted } = rig();
  const result = await restoreFiles(api, staging, "c1", ["a", "b"], () => assert.fail("401"));

  assert.deepEqual(result, { kind: "restored" });
  assert.deepEqual(adopted, [["a", "b"]]);
});

test("one file that cannot be read adopts none and says so", async () => {
  const { api, staging, adopted } = rig("b");
  const result = await restoreFiles(api, staging, "c1", ["a", "b"], () => {});

  assert.equal(result.kind, "failed");
  assert.deepEqual(adopted, []);
});
