import assert from "node:assert/strict";
import { test } from "node:test";

import { KIB } from "./bench-gate-builders.ts";
import {
  FIRST_LOAD_GZIP_BASELINE,
  onboardingGates,
  type OnboardingMeasured,
} from "./bench-gates-onboarding.ts";

function measured(over: Partial<OnboardingMeasured> = {}): OnboardingMeasured {
  return {
    page: {
      welcomeColdMs: 600,
      welcomeMs: [120, 140, 150, 160],
      scanMs: [400, 450, 500, 520],
      machines: 2,
      machinesWithRows: 2,
      stepTasks: [],
      setupRequestsExistingUser: 0,
      setupRequestsAfterDone: 0,
    },
    chunks: { gzipBytes: 9 * KIB, mainGzipBytes: 235_000, files: ["a.js", "a.css"] },
    firstLoadGzipBytes: FIRST_LOAD_GZIP_BASELINE,
    ...over,
  };
}

function failing(over: Partial<OnboardingMeasured>): string[] {
  return onboardingGates(measured(over))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);
}

test("a healthy first run passes every S57 gate", () => {
  assert.deepEqual(failing({}), []);
});

test("a Welcome that paints over 300 ms after the shell fails", () => {
  const page = { ...measured().page, welcomeMs: [400, 400, 400, 400] };

  assert.match(failing({ page }).join(), /Welcome painted/);
});

test("a scan that takes over 2 s to fill both machines fails", () => {
  const page = { ...measured().page, scanMs: [2_500, 2_500, 2_500, 2_500] };

  assert.match(failing({ page }).join(), /Scan of 2 machines/);
});

test("a machine with no rows on arrival fails, so the early scan cannot hide behind a fast time", () => {
  const page = { ...measured().page, machinesWithRows: 1 };

  assert.match(failing({ page }).join(), /rows on arrival/);
});

test("a task over 50 ms while changing steps fails", () => {
  const page = { ...measured().page, stepTasks: [{ start: 10, duration: 80 }] };

  assert.match(failing({ page }).join(), /Step changes/);
});

test("a setup chunk over 40 KiB gzip fails", () => {
  const chunks = { gzipBytes: 41 * KIB, mainGzipBytes: 235_000, files: ["a.js"] };

  assert.match(failing({ chunks }).join(), /chunk, gzip/);
});

test("setup code fetched by an existing user fails, because it must stay lazy", () => {
  const page = { ...measured().page, setupRequestsExistingUser: 1 };

  assert.match(failing({ page }).join(), /existing user/);
});

test("setup code fetched after setup is done fails", () => {
  const page = { ...measured().page, setupRequestsAfterDone: 2 };

  assert.match(failing({ page }).join(), /after setup is done/);
});

test("more than 2 KiB of first-load growth fails", () => {
  assert.match(
    failing({ firstLoadGzipBytes: FIRST_LOAD_GZIP_BASELINE + 2 * KIB + 1 }).join(),
    /First-load bundle growth/,
  );
});
