import assert from "node:assert/strict";
import { test } from "node:test";

import { OWNER, pieces, setup } from "./voice-reader-fixture.ts";
import { watchReading } from "./voice-read-guards.ts";
import { createReplyRequest } from "./voice-reply-request.ts";
import type { Segment } from "./voice-speakable.ts";

function noop(): void {}

for (const action of ["Escape", "navigation"]) {
  test(`${action} still cancels preparation after shared-reader playback finishes`, async () => {
    const { reader, spoken } = setup();
    const target = new EventTarget();
    let finish: (segments: Segment[]) => void = noop;
    let chat: string | null = OWNER.conversationId;
    const read = createReplyRequest({
      reader,
      prepare: () => new Promise<Segment[]>((resolve) => (finish = resolve)),
      watch: (_source: null, owner, stop) =>
        watchReading({
          owner,
          stop,
          target,
          blocks: { newestUserOrdinal: () => 0, subscribeAny: () => noop },
          chatOnScreen: () => chat,
        }),
    });
    const pending = read(null, OWNER);

    reader.start({ ...OWNER, runId: "voice-mode" }, pieces.slice(0, 1));
    spoken[0]?.events.onEnd();

    assert.deepEqual(reader.state(), { kind: "idle" });

    if (action === "Escape") {
      target.dispatchEvent(Object.assign(new Event("keydown"), { key: "Escape" }));
    } else {
      chat = null;
      target.dispatchEvent(new Event("popstate"));
    }

    finish(pieces);
    await pending;

    assert.equal(spoken.length, 1);
    assert.deepEqual(reader.state(), { kind: "idle" });
  });
}

test("Escape or navigation during preparation cancels the pending read", async () => {
  const { reader, spoken } = setup();
  let finish: (segments: Segment[]) => void = noop;
  let stop: () => void = noop;
  const read = createReplyRequest({
    reader,
    prepare: () => new Promise<Segment[]>((resolve) => (finish = resolve)),
    watch: (_source: null, _owner, cancel) => {
      stop = cancel;

      return () => undefined;
    },
  });
  const pending = read(null, OWNER);

  stop();
  finish(pieces);
  await pending;

  assert.equal(spoken.length, 0);
  assert.deepEqual(reader.state(), { kind: "idle" });
});

test("a newer click wins over slow preparation", async () => {
  const { reader, spoken } = setup();
  let finish: (segments: Segment[]) => void = noop;
  const read = createReplyRequest({
    reader,
    prepare: (slow: boolean) =>
      slow ? new Promise<Segment[]>((resolve) => (finish = resolve)) : Promise.resolve(pieces),
    watch: () => () => undefined,
  });
  const pending = read(true, OWNER);

  await read(false, { ...OWNER, runId: "newer" });
  finish(pieces);
  await pending;

  assert.equal(spoken.length, 1);
  assert.equal(reader.state().kind, "reading");
});
