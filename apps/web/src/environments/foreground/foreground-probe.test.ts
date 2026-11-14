import assert from "node:assert/strict";
import { test } from "node:test";

import { createForegroundProbe, decideForeground, PROBE_WAIT_MS } from "./foreground-probe.ts";

test("offline does nothing", () => {
  assert.equal(decideForeground({ hiddenMs: 999_000, idleMs: 99_000, online: false }), "none");
});

test("a live stream after a short hide needs nothing", () => {
  assert.equal(decideForeground({ hiddenMs: 3_000, idleMs: 2_000, online: true }), "none");
});

test("a long hide reconnects even when the last bytes look fresh", () => {
  assert.equal(decideForeground({ hiddenMs: 60_000, idleMs: 1_000, online: true }), "reconnect");
});

test("silence past a heartbeat reconnects at once", () => {
  assert.equal(decideForeground({ hiddenMs: 2_000, idleMs: 25_000, online: true }), "reconnect");
});

test("a quiet stream is probed; an unknown one too", () => {
  assert.equal(decideForeground({ hiddenMs: 2_000, idleMs: 10_000, online: true }), "probe");
  assert.equal(decideForeground({ hiddenMs: 2_000, idleMs: null, online: true }), "probe");
});

function harness(idle: { value: number | null }) {
  const calls = { reconnect: 0 };
  const timers: Array<() => void> = [];
  let clock = 0;
  const run = createForegroundProbe({
    session: {
      reconnect: () => {
        calls.reconnect += 1;
      },
      sync: { idleMs: () => idle.value },
    },
    online: () => true,
    now: () => clock,
    later: (fn, ms) => {
      assert.equal(ms, PROBE_WAIT_MS);
      timers.push(fn);
    },
  });

  return { calls, timers, run, tick: (ms: number) => (clock += ms) };
}

test("a probe reconnects only when nothing arrived meanwhile", () => {
  const idle = { value: 10_000 as number | null };
  const quiet = harness(idle);

  quiet.run(1_000);
  idle.value = 11_500;
  quiet.timers[0]?.();
  assert.equal(quiet.calls.reconnect, 1);

  const live = harness(idle);

  idle.value = 10_000;
  live.run(1_000);
  idle.value = 200;
  live.timers[0]?.();
  assert.equal(live.calls.reconnect, 0);
});

test("wake events inside a second reconnect once", () => {
  const idle = { value: 30_000 as number | null };
  const probe = harness(idle);

  probe.run(1_000);
  probe.tick(200);
  probe.run(1_000);
  assert.equal(probe.calls.reconnect, 1);
  probe.tick(1_500);
  probe.run(1_000);
  assert.equal(probe.calls.reconnect, 2);
});

test("a live stream is never touched", () => {
  const probe = harness({ value: 100 });

  probe.run(500);
  assert.equal(probe.calls.reconnect, 0);
  assert.equal(probe.timers.length, 0);
});
