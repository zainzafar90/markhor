import { KIB, ms, type Gate } from "./bench-gates.ts";
import { p50And95, within } from "./bench-gates-composer.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { AddRun, AttachmentsResult } from "./scenario-attachments.ts";
import type { SteerResult } from "./scenario-steer.ts";
import type { UploadApiResult } from "./scenario-upload-api.ts";

export type InputResults = {
  steer: SteerResult;
  attachments: AttachmentsResult;
  uploads: UploadApiResult;
};

const MIB = KIB * KIB;
const RSS_LIMIT_MIB = 250;

const tileMs = (runs: readonly AddRun[]): number[] =>
  runs.map((run) => run.tileAt - run.dispatchedAt);
const thumbnailMs = (runs: readonly AddRun[]): number[] =>
  runs.map((run) => (run.thumbnailAt ?? Number.NaN) - run.dispatchedAt);
const readyMs = (runs: readonly AddRun[]): number[] =>
  runs.map((run) => run.readyAt - run.dispatchedAt);
const longTaskMs = (runs: readonly AddRun[]): number[] =>
  runs.flatMap((run) => run.longTasks.map((task) => task.duration));

const mb = (runs: readonly AddRun[]): string =>
  `${((runs[0]?.fileBytes ?? Number.NaN) / MIB).toFixed(2)} MiB`;

function rate(bytes: number, values: readonly number[]): string {
  return `${(bytes / MIB / (percentile(values, 0.5) / 1000)).toFixed(0)} MiB/s at p50`;
}

function rssGate(scenario: string, name: string, kib: number): Gate {
  const mib = kib / KIB;

  return {
    scenario,
    name,
    target: `≤ ${RSS_LIMIT_MIB} MiB`,
    measured: `${mib.toFixed(1)} MiB`,
    pass: Number.isFinite(mib) && mib <= RSS_LIMIT_MIB,
  };
}

function heicProxyGates(jpeg: readonly AddRun[]): Gate[] {
  const worst = max(thumbnailMs(jpeg));
  const tasks = longTaskMs(jpeg);

  return [
    {
      scenario: "S10b",
      name: "PROXY (not HEIC): 12 MP JPEG → thumbnail painted, worst run",
      target: "≤ 1500 ms",
      measured: `${ms(worst)} (${jpeg.length} runs)`,
      pass: Number.isFinite(worst) && worst <= 1500,
    },
    {
      scenario: "S10b",
      name: "PROXY (not HEIC): main-thread long tasks, add → thumbnail",
      target: "none > 50 ms",
      measured: tasks.length === 0 ? "none" : `${tasks.length}, longest ${ms(max(tasks))}`,
      pass: tasks.length === 0,
    },
  ];
}

/* S9 and S10 from the wave 2 steer and attachments specs */
export function inputGates({ steer, attachments, uploads }: InputResults): Gate[] {
  const uploadMs = readyMs(attachments.upload);
  const uploadP95 = percentile(uploadMs, 0.95);
  const fileBytes = attachments.upload[0]?.fileBytes ?? Number.NaN;

  return [
    within("S9", "Steer accept, HTTP round trip p95, live fake turn", steer.acceptMs, 100),
    within(
      "S9",
      "Steer click → row painted p95, sender, frame-aligned",
      steer.clicks.map((click) => click.alignedMs),
      50,
    ),
    within("S9", "Steer acked → row painted p95, second page", steer.deviceAckMs, 50),
    rssGate("S9", "Server RSS after 20 steers on one live turn", steer.rssAfterSteersKib),
    within(
      "S10a",
      "Add a 3 MB PNG → tile painted p95, no upload wait",
      tileMs(attachments.png),
      100,
    ),
    ...heicProxyGates(attachments.jpeg),
    {
      scenario: "S10c",
      name: "10 MiB file through the web app → tile ready p95",
      target: "≤ 1000 ms (≥ 20 MiB/s)",
      measured: `${ms(uploadP95)}, ${rate(fileBytes, uploadMs)} (${uploadMs.length} runs)`,
      pass: Number.isFinite(uploadP95) && uploadP95 <= 1000,
    },
    within("S10d", "Send with 3 ready images → HTTP ack p95", uploads.sendAckMs, 150),
    rssGate("S10", "Server RSS, max during a 50 MiB upload", max(uploads.rssDuringKib)),
  ];
}

export function inputNotes({ steer, attachments, uploads }: InputResults): Note[] {
  const { png, jpeg, upload } = attachments;

  return [
    { scenario: "S9", name: "Steer accept p50 / p95", value: p50And95(steer.acceptMs) },
    {
      scenario: "S9",
      name: "Steer click → row painted raw p50 / p95 (vsync wait included)",
      value: p50And95(steer.clicks.map((click) => click.rawMs)),
    },
    {
      scenario: "S9",
      name: "Second page: POST sent → row painted p50 / p95",
      value: p50And95(steer.deviceSendMs),
    },
    { scenario: "S10a", name: "PNG size", value: mb(png) },
    {
      scenario: "S10a",
      name: "PNG thumbnail painted p50 / p95",
      value: p50And95(thumbnailMs(png)),
    },
    { scenario: "S10a", name: "PNG upload ready p50 / p95", value: p50And95(readyMs(png)) },
    {
      scenario: "S10b",
      name: "12 MP JPEG size / thumbnail runs",
      value: `${mb(jpeg)} / ${thumbnailMs(jpeg).map(ms).join(", ")}`,
    },
    {
      scenario: "S10b",
      name: "Real gate: 12 MP HEIC → JPEG on iPhone Safari",
      value: "not measured: Chromium cannot decode HEIC; needs an iPhone Safari run",
    },
    { scenario: "S10c", name: "Web upload runs", value: readyMs(upload).map(ms).join(", ") },
    {
      scenario: "S10c",
      name: "Server rate from node, 10 MiB create + 4 MiB PUTs",
      value: `${p50And95(uploads.rawMs)}, ${rate(uploads.rawBytes, uploads.rawMs)}`,
    },
    {
      scenario: "S10d",
      name: "Send ack p50 / p95 (3 × 1 MiB images)",
      value: p50And95(uploads.sendAckMs),
    },
    {
      scenario: "S10",
      name: "50 MiB upload: RSS before / samples / time",
      value: `${(uploads.rssBeforeKib / KIB).toFixed(1)} MiB / ${uploads.rssDuringKib.length} / ${ms(uploads.bigUploadMs)}`,
    },
  ];
}
