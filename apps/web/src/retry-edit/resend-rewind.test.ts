import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import type { RewindRequest } from "../contract/transfer/rewind-contract.ts";
import type { RewindReply } from "../contract/transfer/rewind-reply-contract.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { filesTaken, resendRewind } from "./resend-rewind.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";

const A = "01920000-0000-7000-8000-00000000000a";
const B = "01920000-0000-7000-8000-00000000000b";

function request(commandId: string, block: string): RewindRequest {
  return { command_id: commandId, block_id: block, expected: 3 };
}

function refused(status: number): ApiResult<RewindReply> {
  return {
    kind: "rejected",
    status,
    error: { environment_id: A, error: "rewind_stale", message: "This chat changed." },
    retryAfterMs: null,
  };
}

test("an old refusal removes its own record and never the newer intent", async () => {
  const unsent = createUnsentStore(memoryStorage());
  const refusal = Promise.withResolvers<ApiResult<RewindReply>>();
  const api = {
    rewind: (_chat: string, body: RewindRequest): Promise<ApiResult<RewindReply>> =>
      body.command_id === A ? refusal.promise : new Promise(() => {}),
  };
  const rewind = resendRewind({ api, unsent }, "c1");
  const first = rewind(request(A, "cmd:one"), "edit one");

  void rewind(request(B, "cmd:two"), "edit two");
  refusal.resolve(refused(409));
  await first;

  const left = unsent.list("c1");

  assert.equal(left.length, 1);
  assert.equal(left[0]?.rewind?.command_id, B);
  assert.equal(left[0]?.text, "edit two");
});

test("a failed save leaves the intents already stored alone and sends nothing", async () => {
  const base = memoryStorage();
  let full = false;
  const storage = {
    ...base,
    get length() {
      return base.length;
    },
    setItem: (key: string, value: string) => {
      if (full) {
        throw new Error("quota");
      }

      base.setItem(key, value);
    },
  };
  const unsent = createUnsentStore(storage);
  let sent = 0;
  const api = {
    rewind: (): Promise<ApiResult<RewindReply>> => {
      sent += 1;

      return new Promise(() => {});
    },
  };
  const rewind = resendRewind({ api, unsent }, "c1");

  void rewind(request(A, "cmd:one"), "edit one");
  full = true;

  const second = await rewind(request(B, "cmd:two"), "edit two");

  assert.equal(second.kind, "unknown");
  assert.equal(filesTaken(second), false);
  assert.equal(sent, 1);
  assert.deepEqual(
    unsent.list("c1").map((each) => each.rewind?.command_id),
    [A],
  );
});

test("a server fault or a lost reply keeps the record; a 4xx refusal drops it", async () => {
  for (const [result, kept] of [
    [refused(500), 1],
    [{ kind: "unknown", reason: "network down" } as const, 1],
    [refused(409), 0],
  ] as const) {
    const unsent = createUnsentStore(memoryStorage());
    const api = { rewind: async (): Promise<ApiResult<RewindReply>> => result };

    await resendRewind({ api, unsent }, "c1")(request(A, "cmd:one"), "edit");

    assert.equal(unsent.list("c1").length, kept);
  }
});

test("a new rewind uses the id its caller made", async () => {
  const unsent = createUnsentStore(memoryStorage());
  const seen: string[] = [];
  const api = {
    rewind: async (_chat: string, body: RewindRequest): Promise<ApiResult<RewindReply>> => {
      seen.push(body.command_id);

      return refused(409);
    },
  };

  await resendRewind({ api, unsent }, "c1")(request(A, "cmd:one"), "edit");

  assert.deepEqual(seen, [A]);
});

test("blocked storage keeps memory only, and a rewind is not sent on memory", async () => {
  const unsent = createUnsentStore(memoryStorage(), false);
  let sent = 0;
  const api = {
    rewind: async (): Promise<ApiResult<RewindReply>> => {
      sent += 1;

      return refused(409);
    },
  };
  const result = await resendRewind({ api, unsent }, "c1")(request(A, "cmd:one"), "edit");

  assert.equal(result.kind, "unknown");
  assert.equal(sent, 0);
  assert.equal(unsent.list("c1").length, 0);
});

test("the files to send are stored with the rewind intent", async () => {
  const unsent = createUnsentStore(memoryStorage());
  const file = "01920000-0000-7000-8000-0000000000f1";
  const api = {
    rewind: (): Promise<ApiResult<RewindReply>> => new Promise(() => {}),
  };

  void resendRewind({ api, unsent }, "c1")(request(A, "cmd:one"), "edit", undefined, undefined, [
    file,
  ]);

  assert.deepEqual(unsent.list("c1")[0]?.attachments, [file]);
});

test("the intent owns the files before the rewind is awaited", async () => {
  const unsent = createUnsentStore(memoryStorage());
  const order: string[] = [];
  const api = {
    rewind: (): Promise<ApiResult<RewindReply>> => {
      order.push("rewind");

      return new Promise(() => {});
    },
  };
  const held = () => order.push(`held:${unsent.list("c1").length}`);

  void resendRewind({ api, unsent, held }, "c1")(request(A, "cmd:one"), "edit");

  assert.deepEqual(order, ["held:1", "rewind"]);
});

test("only a possibly sent rewind takes the files", () => {
  assert.equal(filesTaken(refused(409)), false);
  assert.equal(filesTaken(refused(500)), true);
  assert.equal(filesTaken({ kind: "unknown", reason: "network down" }), true);
});
