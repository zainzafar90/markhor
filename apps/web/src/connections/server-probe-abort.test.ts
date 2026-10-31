import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { EnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import { startProbing } from "./server-probe.ts";

const INFO: EnvironmentInfo = {
  environment_id: "11111111-1111-4111-8111-111111111111",
  journal_generation: 1,
  seq: 4,
  harnesses: ["claude"],
  steer_harnesses: [],
  acp_agents: [],
};

const timers = { setInterval: () => 1, clearInterval: () => undefined };

const settle = (): Promise<void> => new Promise((resolve) => setImmediate(resolve));

test("stopping aborts the checks still waiting on a server", async () => {
  const signals: Array<AbortSignal | undefined> = [];
  const api = {
    getEnvironment: (signal?: AbortSignal) => {
      signals.push(signal);
      return new Promise<ApiResult<EnvironmentInfo>>(() => undefined);
    },
  };

  const stop = startProbing({
    targets: [{ key: "a", api }],
    intervalMs: 20_000,
    timers,
    visible: () => true,
    onState: () => undefined,
  });

  assert.equal(signals[0]?.aborted, false);
  stop();
  assert.equal(signals[0]?.aborted, true);
});

test("a hidden tab sends no check at the start, only once it is shown", async () => {
  let hidden = true;
  let calls = 0;
  const shownRuns: Array<() => void> = [];
  const api = {
    getEnvironment: () => {
      calls += 1;
      return Promise.resolve<ApiResult<EnvironmentInfo>>({ kind: "ok", status: 200, value: INFO });
    },
  };

  startProbing({
    targets: [{ key: "a", api }],
    intervalMs: 20_000,
    timers,
    visible: () => !hidden,
    onShown: (run) => {
      shownRuns.push(run);
      return () => undefined;
    },
    onState: () => undefined,
  });
  await settle();
  assert.equal(calls, 0);

  hidden = false;
  shownRuns.forEach((run) => run());
  await settle();
  assert.equal(calls, 1);
});
