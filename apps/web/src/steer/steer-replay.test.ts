import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import type { AcceptedReply } from "../contract/conversation/reply-contract.ts";
import {
  accepted,
  CONVERSATION,
  ENVIRONMENT,
  manualClock,
  memoryStorage,
  rejected,
  scriptedApi,
  settle,
  type ScriptedApi,
} from "../send/send-test-kit.ts";
import { findSteerRecord, settleSteerRecord, steerRecordKey } from "./steer-record.ts";
import { steerFromComposer, type ComposerSteerResult } from "./steer-replay.ts";

const RUN = "01920000-0000-7000-8000-00000000f001";
const FIRST = "01920000-0000-7000-8000-00000000a003";
const SECOND = "01920000-0000-7000-8000-00000000a004";

function fresh(commandId: string, text: string) {
  return {
    command_id: commandId,
    conversation_id: CONVERSATION,
    text,
    model: null,
    expected_run_id: RUN,
  };
}

function keeping(back: string[]): (text: string) => Promise<boolean> {
  return async (text) => back.push(text) > 0;
}

async function steer(
  storage: ReturnType<typeof memoryStorage>,
  api: Pick<ScriptedApi, "submitCommand">,
  record: ReturnType<typeof fresh> | null,
  restore: (text: string) => Promise<boolean> = async () => false,
): Promise<ComposerSteerResult> {
  const clock = manualClock();
  const deps = { api, clock, storage, restore, onUnauthorized: () => undefined };
  const pending = steerFromComposer(deps, ENVIRONMENT, CONVERSATION, record);

  for (let step = 0; step < 8; step += 1) {
    await settle();
    await clock.advance(30_000);
  }

  return pending;
}

test("an unconfirmed steer survives a reload and the next click replays its id", async () => {
  const storage = memoryStorage();

  assert.equal(
    (await steer(storage, scriptedApi([]), fresh(FIRST, "original"))).kind,
    "unconfirmed",
  );
  assert.equal(storage.items.size, 1);

  const replay = scriptedApi([(body) => accepted(body, true)]);
  const outcome = await steer(storage, replay, fresh(SECOND, "new draft"));

  assert.deepEqual(outcome, { kind: "stored", text: "original" });
  assert.deepEqual(
    replay.calls.map((call) => [call.command_id, call.text]),
    [[FIRST, "original"]],
  );
  assert.equal(storage.items.size, 0);
});

test("on mount a saved steer replays once with its own id; none saved sends nothing", async () => {
  const storage = memoryStorage();
  const idle = scriptedApi([]);

  assert.deepEqual(await steer(storage, idle, null), { kind: "none" });
  assert.equal(idle.calls.length, 0);
  await steer(storage, scriptedApi([]), fresh(FIRST, "original"));

  const replay = scriptedApi([(body) => accepted(body, true)]);

  assert.equal((await steer(storage, replay, null)).kind, "stored");
  assert.equal(replay.calls[0]?.command_id, FIRST);
});

test("a definitive refusal releases the saved steer", async () => {
  const storage = memoryStorage();
  const api = scriptedApi([() => rejected(409, "run_mismatch")]);

  assert.equal((await steer(storage, api, fresh(FIRST, "late"))).kind, "mismatch");
  assert.equal(storage.items.size, 0);
});

test("an older steer ended by mismatch goes back in the box, not into the void", async () => {
  const storage = memoryStorage();
  const back: string[] = [];

  await steer(storage, scriptedApi([]), fresh(FIRST, "original"));

  const api = scriptedApi([() => rejected(409, "run_mismatch")]);
  const outcome = await steer(storage, api, fresh(SECOND, "new draft"), keeping(back));

  assert.equal(outcome.kind, "mismatch");
  assert.deepEqual(back, ["original"]);
  assert.equal(api.calls[0]?.command_id, FIRST);
  assert.equal(storage.items.size, 0);
});

test("an older steer stays saved when it cannot be put back", async () => {
  const storage = memoryStorage();

  await steer(storage, scriptedApi([]), fresh(FIRST, "original"));

  const api = scriptedApi([() => rejected(409, "run_mismatch")]);
  const outcome = await steer(storage, api, fresh(SECOND, "new draft"), () => {
    throw new Error("draft locked");
  });

  assert.equal(outcome.kind, "unsaved");
  assert.ok(outcome.kind === "unsaved" && outcome.message.includes("original"));
  assert.equal(storage.items.size, 1);
});

test("a fresh steer whose draft was replaced meanwhile still goes back in the box", async () => {
  const [back, storage] = [[] as string[], memoryStorage()];
  const api = scriptedApi([() => rejected(409, "run_mismatch")]);
  const outcome = await steer(storage, api, fresh(FIRST, "late"), keeping(back));

  assert.deepEqual(back, ["late"]);
  assert.ok(outcome.kind === "mismatch" && outcome.message.startsWith("Your steer is back"));
  assert.equal(storage.items.size, 0);
});

test("a refused steer the box still holds keeps its own message and is released", async () => {
  const [api, storage] = [scriptedApi([() => rejected(422, "unsupported")]), memoryStorage()];
  const outcome = await steer(storage, api, fresh(FIRST, "late"), async () => false);

  assert.ok(outcome.kind === "refused" && outcome.message.startsWith("The agent cannot"));
  assert.equal(storage.items.size, 0);
});

test("storage that cannot save refuses before any POST", async () => {
  const storage = memoryStorage();
  const api = scriptedApi([]);

  storage.setItem = () => {
    throw new Error("quota exceeded");
  };

  assert.equal((await steer(storage, api, fresh(FIRST, "go"))).kind, "unsaved");
  assert.equal(api.calls.length, 0);
});

test("a broken saved steer is reported and kept, never sent", async () => {
  const storage = memoryStorage();
  const api = scriptedApi([]);
  const key = steerRecordKey(ENVIRONMENT, FIRST);

  storage.setItem(key, "{not json");

  assert.equal((await steer(storage, api, fresh(SECOND, "go"))).kind, "broken");
  assert.equal(api.calls.length, 0);
  assert.equal(storage.getItem(key), "{not json");
});

test("the accepted event settles the saved steer", async () => {
  const storage = memoryStorage();

  await steer(storage, scriptedApi([]), fresh(FIRST, "go"));
  settleSteerRecord(storage, FIRST);

  assert.equal(findSteerRecord(storage, ENVIRONMENT, CONVERSATION), null);
});

test("a delayed replay in one tab never erases another tab's newer steer", async () => {
  const storage = memoryStorage();
  const delayed = Promise.withResolvers<ApiResult<AcceptedReply>>();
  const newerApi = scriptedApi([]);

  await steer(storage, scriptedApi([]), fresh(FIRST, "first"));

  const slow = steer(storage, { submitCommand: () => delayed.promise }, null);

  await settle();
  settleSteerRecord(storage, FIRST);

  const newer = await steer(storage, newerApi, fresh(SECOND, "second"));

  assert.equal(newer.kind, "unconfirmed");
  delayed.resolve(accepted({ ...(newerApi.calls[0] ?? assert.fail()), command_id: FIRST }, true));
  await slow;

  const left = findSteerRecord(storage, ENVIRONMENT, CONVERSATION);

  assert.ok(left?.kind === "valid" && left.record.command_id === SECOND);
});
