import { KIB, atMost, ms, noLongTasks, once, within, type Gate } from "./bench-gate-builders.ts";
import { plainGate, zeroGate, type ChunkSizes } from "./bench-gate-counts.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { OnboardingResult } from "./scenario-onboarding.ts";

const SCENARIO = "S57";
const WELCOME_MS = 300;
const SCAN_MS = 2_000;
const CHUNK_LIMIT_BYTES = 40 * KIB;
const GROWTH_LIMIT_BYTES = 2 * KIB;

/* entry plus preloaded chunks, gzip, at main e6f0397 before onboarding */
export const FIRST_LOAD_GZIP_BASELINE = 255_592;

export type OnboardingMeasured = {
  page: OnboardingResult;
  chunks: ChunkSizes;
  firstLoadGzipBytes: number;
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
  const growth = measured.firstLoadGzipBytes - FIRST_LOAD_GZIP_BASELINE;

  return [
    within(
      SCENARIO,
      "Shell mounted to Welcome painted p95 (setup chunk already fetched)",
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
    plainGate(
      SCENARIO,
      "First-load bundle growth from onboarding, gzip",
      `≤ ${GROWTH_LIMIT_BYTES} B over ${FIRST_LOAD_GZIP_BASELINE} B`,
      `${growth >= 0 ? "+" : ""}${growth} B`,
      growth,
      atMost(growth, GROWTH_LIMIT_BYTES),
    ),
  ];
}

export function onboardingNotes(measured: OnboardingMeasured): Note[] {
  const { page } = measured;

  return [
    { scenario: SCENARIO, name: "Welcome raw p50 / p95", value: p50And95(page.welcomeMs) },
    {
      scenario: SCENARIO,
      name: "First Welcome, with the lazy setup module fetched",
      value: ms(page.welcomeColdMs),
    },
    { scenario: SCENARIO, name: "Scan raw p50 / p95", value: p50And95(page.scanMs) },
    {
      scenario: SCENARIO,
      name: "Method",
      value:
        "each sample is a fresh browser context on the mock app, served by the dev server " +
        "(unminified, no release server), so times are an upper bound. The mock answers an agent " +
        "probe in about 40 ms, not a real CLI's; the 2 s target is borrowed from S45 and the real " +
        "VPS and hub were not measured. Welcome is timed from the app shell mounting, which is " +
        "after the auth gate. Chunk sizes come from the production build",
    },
  ];
}
