import { KIB, atMost, noLongTasks, once, within, type Gate } from "./bench-gate-builders.ts";
import { zeroGate, type ChunkSizes } from "./bench-gate-counts.ts";
import { isolationVerdict, type Isolation } from "./bench-lazy-isolation.ts";
import { p50And95, runs, type Note } from "./bench-notes.ts";
import type { OnboardingResult } from "./scenario-onboarding.ts";

const SCENARIO = "S57";
const WELCOME_MS = 300;
const SCAN_MS = 2_000;
const CHUNK_LIMIT_BYTES = 40 * KIB;

/* literals only the lazy setup flow carries */
export const SETUP_FLOW_MARKERS = [
  "Pick a project and start a chat.",
  "Continue without an agent",
] as const;

export type OnboardingMeasured = {
  page: OnboardingResult;
  chunks: ChunkSizes;
  isolation: Isolation;
};

function check(name: string, ok: boolean, good: string, bad: string): Gate {
  return {
    scenario: SCENARIO,
    name,
    target: good,
    measured: ok ? good : bad,
    value: ok ? 1 : 0,
    kind: "check",
    pass: ok,
  };
}

/* S57 from the wave 6 onboarding specs */
export function onboardingGates(measured: OnboardingMeasured): Gate[] {
  const { page, chunks } = measured;
  const isolation = isolationVerdict(measured.isolation);

  return [
    within(
      SCENARIO,
      "Shell mounted to Welcome painted p95, cold browser",
      page.welcomeMs,
      WELCOME_MS,
    ),
    within(
      SCENARIO,
      "Scan of 2 machines, Get started to all rows painted p95",
      page.scanMs,
      SCAN_MS,
    ),
    check(
      "Every machine has its agent rows on arrival at Agents",
      page.machinesWithRows >= page.machines && page.machines >= 2,
      `${page.machines} of ${page.machines} machines`,
      `${page.machinesWithRows} of ${page.machines} machines`,
    ),
    noLongTasks(SCENARIO, "Step changes: tasks over 50 ms", page.stepTasks),
    once(
      SCENARIO,
      "Setup chunk, gzip",
      "≤ 40 KiB",
      `${(chunks.gzipBytes / KIB).toFixed(1)} KiB in ${chunks.files.length} files`,
      chunks.gzipBytes / KIB,
      atMost(chunks.gzipBytes, CHUNK_LIMIT_BYTES),
    ),
    zeroGate(
      SCENARIO,
      "Setup code requested on a normal load of an existing user",
      page.setupRequestsExistingUser,
    ),
    zeroGate(
      SCENARIO,
      "Setup code requested on a load after setup is done",
      page.setupRequestsAfterDone,
    ),
    check(
      "The setup flow stays out of the first load",
      isolation.ok,
      "no setup string in the entry or its preloads",
      isolation.said,
    ),
  ];
}

export function onboardingNotes(measured: OnboardingMeasured): Note[] {
  const { page } = measured;

  return [
    { scenario: SCENARIO, name: "Welcome raw p50 / p95", value: p50And95(page.welcomeMs) },
    { scenario: SCENARIO, name: "Welcome samples in order (ms)", value: runs(page.welcomeMs) },
    { scenario: SCENARIO, name: "Scan raw p50 / p95", value: p50And95(page.scanMs) },
    {
      scenario: SCENARIO,
      name: "Method",
      value:
        "the mock app, built into one bundle with the mock compiled in (a development-mode " +
        "build: React's dev build, no release server) and served by vite preview, so times are " +
        "an upper bound. Every sample is a fresh browser context, no HTTP cache. Welcome is " +
        "timed from the app shell mounting, " +
        "which is after the auth gate; the scan clock starts on the Get started click. The mock answers an agent probe in " +
        "about 40 ms, not a real CLI's; the 2 s target is borrowed from S45 and the real VPS " +
        "and hub were not measured. Chunk sizes and first-load growth come from the production " +
        "build",
    },
  ];
}
