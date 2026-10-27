import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/zenro-api.ts";
import type { RewindRequest } from "../contract/rewind-contract.ts";
import type { RewindReply } from "../contract/rewind-reply-contract.ts";
import type { SettingStorage } from "../settings/device-storage.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { resendRewind } from "./resend-rewind.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";

const A = "01920000-0000-7000-8000-00000000000a";
const B = "01920000-0000-7000-8000-00000000000b";

function request(commandId: string, block: string): RewindRequest {
  return { command_id: commandId, block_id: block, expected: 3 };
}

const REFUSED: ApiResult<RewindReply> = {
  kind: "rejected",
  status: 409,
  error: { environment_id: A, error: "rewind_stale", message: "This chat changed." },
  retryAfterMs: null,
};

test("an old refusal does not delete the newer intent another tab stored", async () => {
  const unsent = createUnsentStore(memoryStorage());
  const refusal = Promise.withResolvers<ApiResult<RewindReply>>();
  const api = {
    rewind: (_chat: string, body: RewindRequest): Promise<ApiResult<RewindReply>> =>
      body.command_id === A ? refusal.promise : new Promise(() => {}),
  };
  const rewind = resendRewind({ api, unsent }, "c1");
  const first = rewind(request(A, "cmd:one"), "edit one");

  void rewind(request(B, "cmd:two"), "edit two");
  refusal.resolve(REFUSED);
  await first;

  assert.equal(unsent.read("c1")?.rewind?.command_id, B);
  assert.equal(unsent.read("c1")?.text, "edit two");
});

test("a rewind is never sent when its intent could not be kept", async () => {
  const full: SettingStorage = {
    getItem: () => null,
    setItem: () => {
      throw new Error("quota");
    },
    removeItem: () => {},
  };
  const unsent = createUnsentStore(full);
  let sent = 0;
  const api = {
    rewind: async (): Promise<ApiResult<RewindReply>> => {
      sent += 1;

      return REFUSED;
    },
  };
  const result = await resendRewind({ api, unsent }, "c1")(request(A, "cmd:one"), "edit");

  assert.equal(sent, 0);
  assert.equal(result.kind, "unknown");
  assert.equal(unsent.read("c1"), null);
});

test("a new rewind uses the id its caller made", async () => {
  const unsent = createUnsentStore(memoryStorage());
  const seen: string[] = [];
  const api = {
    rewind: async (_chat: string, body: RewindRequest): Promise<ApiResult<RewindReply>> => {
      seen.push(body.command_id);

      return REFUSED;
    },
  };

  await resendRewind({ api, unsent }, "c1")(request(A, "cmd:one"), "edit");

  assert.deepEqual(seen, [A]);
});
