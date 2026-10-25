import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/zenro-api.ts";
import type { OkReply, ResolveCommand } from "../contract/reply-contract.ts";
import {
  accepted,
  CONVERSATION,
  ENVIRONMENT,
  manualClock,
  rejected,
  scriptedApi,
} from "../send/send-test-kit.ts";
import { steerQueued } from "./steer-queued.ts";

const ROW = "01920000-0000-7000-8000-00000000a009";
const RUN = "01920000-0000-7000-8000-00000000f001";

function fakeApi(steerReply: Parameters<typeof scriptedApi>[0], cancel: ApiResult<OkReply>) {
  const log: string[] = [];
  const steer = scriptedApi(steerReply);

  return {
    log,
    steer,
    api: {
      submitCommand: async (...args: Parameters<typeof steer.submitCommand>) => {
        log.push(`steer:${args[1].text}`);
        return steer.submitCommand(...args);
      },
      resolveCommand: async (commandId: string, body: ResolveCommand) => {
        log.push(`${body.action}:${commandId}`);
        return cancel;
      },
    },
  };
}

const OK: ApiResult<OkReply> = { kind: "ok", status: 200, value: { environment_id: ENVIRONMENT } };

function steerRow(api: ReturnType<typeof fakeApi>["api"]) {
  return steerQueued(
    { api, clock: manualClock(), onUnauthorized: () => undefined },
    { conversationId: CONVERSATION, rowCommandId: ROW, text: "next", runId: RUN },
    ENVIRONMENT,
  );
}

test("the queued row is cancelled only after the server stored the steer", async () => {
  const fake = fakeApi([(body) => accepted(body, false)], OK);

  assert.deepEqual(await steerRow(fake.api), { kind: "steered" });
  assert.deepEqual(fake.log, ["steer:next", `cancel:${ROW}`]);
});

test("a refused steer leaves the queued row alone", async () => {
  const fake = fakeApi([() => rejected(409, "run_mismatch")], OK);
  const outcome = await steerRow(fake.api);

  assert.equal(outcome.kind, "failed");
  assert.deepEqual(fake.log, ["steer:next"]);
});

test("a failed cancel after a stored steer says the copy is still queued", async () => {
  const fake = fakeApi([(body) => accepted(body, false)], rejected(400, "invalid"));
  const outcome = await steerRow(fake.api);

  assert.equal(outcome.kind, "copy_left");
});
