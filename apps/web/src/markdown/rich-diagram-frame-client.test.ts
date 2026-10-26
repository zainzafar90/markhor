import assert from "node:assert/strict";
import { test, type TestContext } from "node:test";

import {
  createFrameClient,
  type FrameEvents,
  type FramePort,
} from "./rich-diagram-frame-client.ts";
import type { DiagramTheme, FrameRequest } from "./rich-diagram-protocol.ts";

const THEME: DiagramTheme = { signature: "t", dark: false, vars: {} };

const SVG = '<svg viewBox="0 0 200 100"></svg>';

function harness(
  context: TestContext,
  options = { timeoutMs: 3_000, readyTimeoutMs: 10_000, idleMs: 60_000 },
) {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const posted: FrameRequest[] = [];
  const ports: Array<{ events: FrameEvents; destroyed: boolean }> = [];
  const client = createFrameClient({
    ...options,
    open(events): FramePort {
      const record = { events, destroyed: false };

      ports.push(record);

      return {
        post: (request) => posted.push(request),
        destroy: () => {
          record.destroyed = true;
        },
      };
    },
  });

  return {
    client,
    posted,
    ports,
    ready: () => ports.at(-1)?.events.onReply({ type: "ready" }),
    done: (id: number, svg = SVG) => ports.at(-1)?.events.onReply({ type: "done", id, svg }),
    tick: (ms: number) => context.mock.timers.tick(ms),
  };
}

test("the frame opens on the first drawing and nothing posts until it is ready", async (context) => {
  const h = harness(context);

  assert.equal(h.ports.length, 0);

  const drawing = h.client.draw("graph TD\nA-->B", THEME);

  assert.equal(h.ports.length, 1);
  assert.equal(h.posted.length, 0);
  h.ready();
  assert.equal(h.posted.length, 1);
  h.done(h.posted[0]?.id ?? -1);
  assert.deepEqual(await drawing.result, { kind: "drawn", svg: SVG, width: 200 });
});

test("one drawing runs at a time, so a slow diagram is bounded but never overlaps another", async (context) => {
  const h = harness(context);
  const first = h.client.draw("a", THEME);
  const second = h.client.draw("b", THEME);

  h.ready();
  assert.equal(h.posted.length, 1);
  h.done(h.posted[0]?.id ?? -1);
  await first.result;
  assert.equal(h.posted.length, 2);
  h.done(h.posted[1]?.id ?? -1);
  assert.equal((await second.result).kind, "drawn");
});

test("a drawing past 3 s fails alone, the frame is rebuilt and the next one still draws", async (context) => {
  const h = harness(context);
  const slow = h.client.draw("slow", THEME);
  const next = h.client.draw("next", THEME);

  h.ready();
  h.tick(3_000);

  const result = await slow.result;

  assert.ok(result.kind === "failed" && result.reason.includes("3 s"));
  assert.equal(h.ports[0]?.destroyed, true);
  assert.equal(h.ports.length, 2);
  h.ready();
  h.done(h.posted.at(-1)?.id ?? -1);
  assert.equal((await next.result).kind, "drawn");
});

test("a queued drawing's clock starts when it is posted, not when it is asked for", async (context) => {
  const h = harness(context);
  const first = h.client.draw("a", THEME);
  const second = h.client.draw("b", THEME);

  h.ready();
  h.tick(2_500);
  h.done(h.posted[0]?.id ?? -1);
  await first.result;
  h.tick(2_500);
  h.done(h.posted[1]?.id ?? -1);
  assert.equal((await second.result).kind, "drawn");
});

test("an engine error and an unsafe drawing both become a failed result with a reason", async (context) => {
  const h = harness(context);
  const bad = h.client.draw("x", THEME);
  const unsafe = h.client.draw("y", THEME);

  h.ready();
  h.ports[0]?.events.onReply({ type: "failed", id: h.posted[0]?.id ?? -1, reason: "Parse error" });
  assert.deepEqual(await bad.result, { kind: "failed", reason: "Parse error", transient: false });
  h.done(h.posted[1]?.id ?? -1, "<svg><script>1</script></svg>");
  assert.equal((await unsafe.result).kind, "failed");
});

test("cancelling a queued drawing never posts it", async (context) => {
  const h = harness(context);
  const first = h.client.draw("a", THEME);
  const second = h.client.draw("b", THEME);

  second.cancel();
  h.ready();
  h.done(h.posted[0]?.id ?? -1);
  await first.result;

  assert.equal(h.posted.length, 1);
  assert.deepEqual(await second.result, { kind: "cancelled" });
});

test("replies for unknown ids are ignored", async (context) => {
  const h = harness(context);
  const drawing = h.client.draw("a", THEME);

  h.ready();
  h.done(999);
  h.done(h.posted[0]?.id ?? -1);

  assert.equal((await drawing.result).kind, "drawn");
});

test("a frame that never gets ready fails what is waiting, so no diagram hangs on a dead engine", async (context) => {
  const h = harness(context);
  const drawing = h.client.draw("a", THEME);

  h.tick(10_000);

  const result = await drawing.result;

  assert.ok(result.kind === "failed" && result.reason.includes("start"));
  assert.equal(h.ports[0]?.destroyed, true);
});

test("a frame that goes away mid-drawing fails that drawing and rebuilds for the next", async (context) => {
  const h = harness(context);
  const drawing = h.client.draw("a", THEME);

  h.ready();
  h.ports[0]?.events.onGone("the frame was removed");

  assert.equal((await drawing.result).kind, "failed");

  void h.client.draw("b", THEME);
  assert.equal(h.ports.length, 2);
});

test("the frame reporting its engine script did not load fails what waits at once", async (context) => {
  const h = harness(context);
  const drawing = h.client.draw("a", THEME);

  h.ports[0]?.events.onReply({ type: "gone", reason: "engine script did not load" });

  const result = await drawing.result;

  assert.ok(result.kind === "failed" && result.reason.includes("engine script did not load"));
  assert.equal(h.ports[0]?.destroyed, true);
});

test("an idle frame is dropped to free the engine's memory and rebuilt on the next drawing", async (context) => {
  const h = harness(context);
  const drawing = h.client.draw("a", THEME);

  h.ready();
  h.done(h.posted[0]?.id ?? -1);
  await drawing.result;
  h.tick(59_999);
  assert.equal(h.ports[0]?.destroyed, false);
  h.tick(1);
  assert.equal(h.ports[0]?.destroyed, true);

  void h.client.draw("b", THEME);
  assert.equal(h.ports.length, 2);
});

test("a new drawing before the idle time keeps the frame", async (context) => {
  const h = harness(context);
  const first = h.client.draw("a", THEME);

  h.ready();
  h.done(h.posted[0]?.id ?? -1);
  await first.result;
  h.tick(50_000);

  const second = h.client.draw("b", THEME);

  h.done(h.posted[1]?.id ?? -1);
  await second.result;
  h.tick(50_000);

  assert.equal(h.ports.length, 1);
  assert.equal(h.ports[0]?.destroyed, false);
});
