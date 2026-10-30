import assert from "node:assert/strict";
import { test } from "node:test";

import { decodeTerminalEvent, largestGapMs, procCpuMs } from "./bench-terminal-events.ts";

function message(event: string, data: unknown, id: string | null = null) {
  return { kind: "message" as const, id, event, data: JSON.stringify(data) };
}

test("an output event carries its start offset and the text it decoded", () => {
  const event = decodeTerminalEvent(message("output", { offset: 4096, data: "aGVsbG8K" }), 10);

  assert.deepEqual(event, {
    kind: "output",
    at: 10,
    offset: 4096,
    length: 6,
    dropped: false,
    tail: "hello\n",
  });
});

test("a snapshot says whether earlier output was dropped and how many bytes it holds", () => {
  const data = Buffer.alloc(2_000, "y").toString("base64");
  const event = decodeTerminalEvent(message("snapshot", { offset: 9, dropped: true, data }), 3);

  assert.equal(event?.kind, "snapshot");
  assert.equal(event?.dropped, true);
  assert.equal(event?.length, 2_000);
  assert.equal(event?.tail.length, 64, "only the tail of a big event is kept");
});

test("the ended event has no bytes", () => {
  const event = decodeTerminalEvent(message("ended", { reason: "closed", exit_code: null }), 1);

  assert.equal(event?.kind, "ended");
  assert.equal(event?.length, 0);
});

test("a keep-alive comment is not an event, so an idle stream counts none", () => {
  assert.equal(decodeTerminalEvent({ kind: "comment", text: "heartbeat" }, 1), null);
});

test("an event name the server does not send is an error, not a skipped line", () => {
  assert.throws(() => decodeTerminalEvent(message("resync", {}), 1), /unknown terminal event/);
});

test("an output event without text is an error", () => {
  assert.throws(() => decodeTerminalEvent(message("output", { offset: 1 }), 1), /data/);
});

test("the largest gap is the longest wait between two arrivals", () => {
  assert.equal(largestGapMs([0, 5, 9, 40, 44]), 31);
});

test("fewer than two arrivals have no gap to report", () => {
  assert.equal(largestGapMs([]), 0);
  assert.equal(largestGapMs([7]), 0);
});

test("linux cpu time adds user and system ticks, even with spaces in the name", () => {
  const stat = "4242 (markhor serve) S 1 4242 4242 0 -1 4194560 100 0 0 0 150 50 0 0 20 0 1 0 98";

  assert.equal(procCpuMs(stat, 100), 2_000);
});

test("a stat line that is cut short is an error", () => {
  assert.throws(() => procCpuMs("4242 (x) S 1", 100), /too short/);
});
