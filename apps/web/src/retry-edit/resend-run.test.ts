import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import type { RewindPreview } from "../contract/rewind-contract.ts";
import type { RewindReply } from "../contract/rewind-reply-contract.ts";
import { startResend, type ResendDeps } from "./resend-run.ts";

const ENV = "00000000-0000-7000-8000-000000000001";

function preview(patch: Partial<RewindPreview> = {}): RewindPreview {
  return {
    environment_id: ENV,
    run_id: "r",
    ordinal: 3,
    turns: 1,
    chat: { state: "available" },
    files: { state: "available", files: [], skipped: [] },
    ...patch,
  };
}

function ok<T>(value: T): ApiResult<T> {
  return { kind: "ok", status: 200, value };
}

function reply(text: string): RewindReply {
  return {
    environment_id: ENV,
    replayed: false,
    state: { rewind_id: uuidV7(), from_ordinal: 3, turns: 1, files_restored: 0, undoable: true },
    text,
  };
}

type Rig = { deps: ResendDeps; calls: string[]; sent: string[] };

function rig(options: {
  preview?: ApiResult<RewindPreview>;
  rewind?: ApiResult<RewindReply>;
  sendFails?: boolean;
}): Rig {
  const calls: string[] = [];
  const sent: string[] = [];
  const deps: ResendDeps = {
    api: {
      previewRewind: async () => {
        calls.push("preview");
        return options.preview ?? ok(preview());
      },
      rewind: async (_chat, body) => {
        calls.push(`rewind:${body.files === undefined ? "chat" : "files"}`);
        return options.rewind ?? ok(reply("server text"));
      },
    },
    chat: "c1",
    newestUserOrdinal: () => 7,
    onUnauthorized: () => assert.fail("unexpected 401"),
    finish: (text) => {
      sent.push(text);

      return options.sendFails === true
        ? { kind: "not_sent", message: "Not sent: still connecting." }
        : { kind: "sent" };
    },
  };

  return { deps, calls, sent };
}

test("retry on the latest turn rewinds then sends the server's text and never asks", async () => {
  const { deps, calls, sent } = rig({});
  const started = await startResend(deps, "cmd:a", null);

  assert.deepEqual(started, { kind: "done", outcome: { kind: "sent" } });
  assert.deepEqual(calls, ["preview", "rewind:chat"]);
  assert.deepEqual(sent, ["server text"]);
});

test("edit sends the edited text, not the old turn's text", async () => {
  const { deps, sent } = rig({});

  await startResend(deps, "cmd:a", "new words");

  assert.deepEqual(sent, ["new words"]);
});

test("an earlier turn stops at the confirm and rewinds nothing yet", async () => {
  const { deps, calls, sent } = rig({ preview: ok(preview({ turns: 3 })) });
  const started = await startResend(deps, "cmd:a", null);

  assert.equal(started.kind, "confirm");
  assert.deepEqual(calls, ["preview"]);
  assert.deepEqual(sent, []);
});

test("the rewind carries the ordinal the client shows so a stale view is refused", async () => {
  const seen: number[] = [];
  const { deps } = rig({});

  deps.api.rewind = async (_chat, body) => {
    seen.push(body.expected);

    return ok(reply("x"));
  };

  await startResend(deps, "cmd:a", null);

  assert.deepEqual(seen, [7]);
});

test("a refused rewind sends nothing and says why", async () => {
  const { deps, sent } = rig({
    rewind: {
      kind: "rejected",
      status: 409,
      error: { environment_id: ENV, error: "rewind_stale", message: "This chat changed." },
      retryAfterMs: null,
    },
  });
  const started = await startResend(deps, "cmd:a", null);

  assert.equal(started.kind, "failed");
  assert.deepEqual(sent, []);
});

test("an agent that cannot cut the chat fails before any rewind with its reason", async () => {
  const { deps, calls } = rig({
    preview: ok(preview({ chat: { state: "unavailable", reason: "pi cannot rewind a chat yet" } })),
  });
  const started = await startResend(deps, "cmd:a", null);

  assert.deepEqual(started, { kind: "failed", message: "pi cannot rewind a chat yet" });
  assert.deepEqual(calls, ["preview"]);
});

test("a send that fails after the rewind is reported as not sent, never as a failed rewind", async () => {
  const { deps, calls } = rig({ sendFails: true });
  const started = await startResend(deps, "cmd:a", null);

  assert.deepEqual(started, {
    kind: "done",
    outcome: { kind: "not_sent", message: "Not sent: still connecting." },
  });
  assert.deepEqual(calls, ["preview", "rewind:chat"]);
});

test("a preview that cannot load fails without rewinding", async () => {
  const { deps, calls } = rig({ preview: { kind: "unknown", reason: "network down" } });
  const started = await startResend(deps, "cmd:a", null);

  assert.deepEqual(started, { kind: "failed", message: "network down" });
  assert.deepEqual(calls, ["preview"]);
});
