import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { EnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import { probeServer, startProbing, type ProbeState, type ProbeTarget } from "./server-probe.ts";

const INFO: EnvironmentInfo = {
  environment_id: "11111111-1111-4111-8111-111111111111",
  journal_generation: 1,
  seq: 4,
  harnesses: ["claude", "codex"],
  steer_harnesses: [],
  acp_agents: [],
};

function apiReturning(result: ApiResult<EnvironmentInfo>): ProbeTarget["api"] {
  return { getEnvironment: () => Promise.resolve(result) };
}

function rejected(status: number): ApiResult<EnvironmentInfo> {
  return {
    kind: "rejected",
    status,
    error: { environment_id: null, error: "unauthorized", message: "no" },
    retryAfterMs: null,
  };
}

test("a reply from the environment endpoint reads as online with its agents", async () => {
  const state = await probeServer(apiReturning({ kind: "ok", status: 200, value: INFO }));

  assert.deepEqual(state, {
    kind: "online",
    environmentId: INFO.environment_id,
    agents: ["claude", "codex"],
  });
});

test("a refused token is told apart from a server that cannot be reached", async () => {
  assert.deepEqual(await probeServer(apiReturning(rejected(401))), { kind: "unauthorized" });
  assert.deepEqual(await probeServer(apiReturning({ kind: "unknown", reason: "timed out" })), {
    kind: "offline",
    reason: "timed out",
  });
});

test("any other refusal still means offline, with the server's own words", async () => {
  assert.deepEqual(await probeServer(apiReturning(rejected(503))), {
    kind: "offline",
    reason: "no",
  });
});

type Clock = {
  timers: {
    setInterval(run: () => void, ms: number): number;
    clearInterval(handle: number): void;
  };
  tick(): void;
  running(): boolean;
};

function fakeClock(): Clock {
  let run: (() => void) | null = null;

  return {
    timers: {
      setInterval(next) {
        run = next;
        return 1;
      },
      clearInterval() {
        run = null;
      },
    },
    tick: () => run?.(),
    running: () => run !== null,
  };
}

const settle = (): Promise<void> => new Promise((resolve) => setImmediate(resolve));

test("probing checks every server at once, then again on each tick, until stopped", async () => {
  const clock = fakeClock();
  const seen: string[] = [];
  let calls = 0;
  const api = {
    getEnvironment: () => {
      calls += 1;
      return Promise.resolve<ApiResult<EnvironmentInfo>>({ kind: "ok", status: 200, value: INFO });
    },
  };
  const stop = startProbing({
    targets: [
      { key: "a", api },
      { key: "b", api },
    ],
    intervalMs: 20_000,
    timers: clock.timers,
    visible: () => true,
    onState: (key: string, state: ProbeState) => seen.push(`${key}:${state.kind}`),
  });

  await settle();
  assert.equal(calls, 2);

  clock.tick();
  await settle();
  assert.equal(calls, 4);

  stop();
  assert.equal(clock.running(), false);
});

test("a hidden tab is not polled, so the view costs nothing while unseen", async () => {
  const clock = fakeClock();
  let calls = 0;
  let visible = true;
  const api = {
    getEnvironment: () => {
      calls += 1;
      return Promise.resolve<ApiResult<EnvironmentInfo>>({ kind: "ok", status: 200, value: INFO });
    },
  };

  startProbing({
    targets: [{ key: "a", api }],
    intervalMs: 20_000,
    timers: clock.timers,
    visible: () => visible,
    onState: () => undefined,
  });
  await settle();
  visible = false;
  clock.tick();
  await settle();

  assert.equal(calls, 1);
});

test("a reply that lands after the view closed is dropped", async () => {
  const clock = fakeClock();
  const seen: string[] = [];
  const stop = startProbing({
    targets: [{ key: "a", api: apiReturning({ kind: "ok", status: 200, value: INFO }) }],
    intervalMs: 20_000,
    timers: clock.timers,
    visible: () => true,
    onState: (key) => seen.push(key),
  });

  stop();
  await settle();

  assert.deepEqual(seen, []);
});

test("a slow server is not asked again while its last check is still waiting", async () => {
  const clock = fakeClock();
  let calls = 0;
  const api = {
    getEnvironment: () => {
      calls += 1;
      return new Promise<ApiResult<EnvironmentInfo>>(() => undefined);
    },
  };

  startProbing({
    targets: [{ key: "a", api }],
    intervalMs: 20_000,
    timers: clock.timers,
    visible: () => true,
    onState: () => undefined,
  });
  clock.tick();
  clock.tick();
  await settle();

  assert.equal(calls, 1);
});
