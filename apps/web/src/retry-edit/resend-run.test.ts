import assert from "node:assert/strict";
import { test } from "node:test";

import { ENV, ok, preview, rig } from "./resend-run-rig.ts";
import { startResend } from "./resend-run.ts";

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
  const { deps } = rig({ seen });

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

  assert.deepEqual(started, {
    kind: "failed",
    message: "No reply from this server. It may have gone through; check before trying again.",
  });
  assert.deepEqual(calls, ["preview"]);
});

test("cancelling during a slow preview rewinds and sends nothing", async () => {
  let cancelled = false;
  const { deps, calls, sent } = rig({ cancelled: () => cancelled });
  const slow = deps.api.previewRewind;

  deps.api.previewRewind = async (chat, block) => {
    const shown = await slow(chat, block);

    cancelled = true;

    return shown;
  };

  const started = await startResend(deps, "cmd:a", "edited");

  assert.deepEqual(started, { kind: "cancelled" });
  assert.deepEqual(calls, ["preview"]);
  assert.deepEqual(sent, []);
});
