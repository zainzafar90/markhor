import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { ChatGroupReply } from "../contract/conversation/chat-group-contract.ts";
import type { CreateChatGroup } from "../contract/conversation/chat-group-request-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { buildGroupRequest, newChatGroupIds } from "./chat-group-request.ts";
import { postChatGroup } from "./chat-group-send.ts";

const OPEN_CHAT = "01920000-0000-7000-8000-00000000c001";

function request(): CreateChatGroup {
  return buildGroupRequest(newChatGroupIds(OPEN_CHAT, 2), {
    text: "Compare.",
    projectId: null,
    placement: "in_folder",
    targets: [
      { harness: "claude", model: null, effort: null },
      { harness: "claude", model: null, effort: null },
    ],
    attachments: [],
    imagesAsFiles: false,
  });
}

function replyFor(body: CreateChatGroup): ChatGroupReply {
  return {
    environment_id: "01920000-0000-7000-8000-00000000e001",
    replayed: false,
    group: {
      group_id: body.group_id,
      title: body.text,
      placement: body.placement,
      project_id: null,
      created_at: "2026-10-26T10:00:00Z",
      members: [],
    },
  };
}

function rig(results: ApiResult<ChatGroupReply>[]) {
  const sent: CreateChatGroup[] = [];
  const waits: number[] = [];

  return {
    sent,
    waits,
    api: {
      createChatGroup: (body: CreateChatGroup): Promise<ApiResult<ChatGroupReply>> => {
        sent.push(body);

        return Promise.resolve(
          results.shift() ?? { kind: "unknown", reason: "network error: out of results" },
        );
      },
    },
    sleep: (ms: number): Promise<void> => {
      waits.push(ms);

      return Promise.resolve();
    },
  };
}

test("a lost reply is retried with the same ids, so the server replays instead of duplicating", async () => {
  const body = request();
  const lost: ApiResult<ChatGroupReply> = { kind: "unknown", reason: "network error: dropped" };
  const { api, sent, sleep } = rig([
    lost,
    lost,
    { kind: "ok", status: 200, value: replyFor(body) },
  ]);
  const outcome = await postChatGroup(api, body, sleep);

  assert.equal(outcome.kind, "sent");
  assert.equal(sent.length, 3);
  assert.ok(sent.every((each) => JSON.stringify(each) === JSON.stringify(body)));
});

test("retries back off, so a down server is not hammered", async () => {
  const body = request();
  const lost: ApiResult<ChatGroupReply> = { kind: "unknown", reason: "network error: dropped" };
  const { api, waits, sleep } = rig([
    lost,
    lost,
    { kind: "ok", status: 200, value: replyFor(body) },
  ]);

  await postChatGroup(api, body, sleep);

  assert.deepEqual(waits, [1_000, 2_000]);
});

test("a refusal is not retried, since the same body would be refused again", async () => {
  const refused: ApiResult<ChatGroupReply> = {
    kind: "rejected",
    status: 400,
    retryAfterMs: null,
    error: { environment_id: null, error: "invalid", message: "too many targets" },
  };
  const { api, sent, sleep } = rig([refused]);
  const outcome = await postChatGroup(api, request(), sleep);

  assert.equal(outcome.kind, "failed");
  assert.equal(sent.length, 1);
});

test("a 401 stops with unauthorized so the session can end", async () => {
  const denied: ApiResult<ChatGroupReply> = {
    kind: "rejected",
    status: 401,
    retryAfterMs: null,
    error: { environment_id: null, error: "unauthorized", message: "no token" },
  };
  const { api, sleep } = rig([denied]);

  assert.deepEqual(await postChatGroup(api, request(), sleep), { kind: "unauthorized" });
});

test("a reused group id is reported with the compare copy, not a raw code", async () => {
  const conflict: ApiResult<ChatGroupReply> = {
    kind: "rejected",
    status: 409,
    retryAfterMs: null,
    error: {
      environment_id: null,
      error: "group_id_conflict",
      message: "group_id was already used with a different request",
    },
  };
  const { api, sleep } = rig([conflict]);
  const outcome = await postChatGroup(api, request(), sleep);

  assert.ok(outcome.kind === "failed");
  assert.match(workspaceErrorCopy(outcome.failure, { envLabel: "Mac" }), /clashed with an earlier/);
});

test("giving up after many lost replies says the outcome is unknown", async () => {
  const lost: ApiResult<ChatGroupReply> = { kind: "unknown", reason: "network error: dropped" };
  const { api, sent, sleep } = rig(Array.from({ length: 20 }, () => lost));
  const outcome = await postChatGroup(api, request(), sleep);

  assert.ok(outcome.kind === "failed");
  assert.equal(outcome.failure.kind, "unknown");
  assert.equal(sent.length, 8);
});
