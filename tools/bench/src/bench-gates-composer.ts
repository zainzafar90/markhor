import { KIB, ms, type Gate } from "./bench-gates.ts";
import type { Note } from "./bench-notes.ts";
import { max, percentile } from "./bench-stats.ts";
import type { KeyPaint } from "./page-composer.ts";
import type { ComposerResult } from "./scenario-composer.ts";
import type { MentionResult } from "./scenario-mention.ts";

export type ComposerResults = { composer: ComposerResult; mention: MentionResult };

const raw = (samples: readonly KeyPaint[]): number[] => samples.map((sample) => sample.rawMs);
const aligned = (samples: readonly KeyPaint[]): number[] =>
  samples.map((sample) => sample.alignedMs);

export function within(scenario: string, name: string, values: number[], limit: number): Gate {
  const p95 = percentile(values, 0.95);

  return {
    scenario,
    name,
    target: `≤ ${limit} ms`,
    measured: `${ms(p95)} (${values.length} samples)`,
    pass: Number.isFinite(p95) && p95 <= limit,
  };
}

/* S11 and S12 from the wave 2 composer spec */
export function composerGates({ composer, mention }: ComposerResults): Gate[] {
  const rssMib = mention.rssKib / KIB;
  const coldWorst = max(raw(mention.cold));

  return [
    within("S11", "Keystroke → paint p95, menu closed, frame-aligned", aligned(composer.keys), 16),
    within("S11", "`/` → menu rows painted p95, cached list", raw(composer.slash), 50),
    within(
      "S11",
      "ArrowUp → recalled prompt painted p95, frame-aligned",
      aligned(composer.recall),
      16,
    ),
    within("S11", "Stash save → box cleared p95, local server", raw(composer.stash), 300),
    within("S12", "`@` query → rows p95, 100k-file repo, warm", raw(mention.warm), 100),
    {
      scenario: "S12",
      name: "`@` first query → rows, cold index, worst run",
      target: "≤ 500 ms",
      measured: `${ms(coldWorst)} (${mention.cold.length} runs)`,
      pass: Number.isFinite(coldWorst) && coldWorst <= 500,
    },
    {
      scenario: "S12",
      name: "File-list requests during warm queries",
      target: "0",
      measured: String(mention.warmRequests),
      pass: mention.warmRequests === 0,
    },
    {
      scenario: "S12",
      name: "Cut results say so",
      target: "a note",
      measured: mention.cutNote ?? "none",
      pass: mention.cutNote !== null && mention.cutNote.trim() !== "",
    },
    {
      scenario: "S12",
      name: "Server RSS with an `@` listing",
      target: "≤ 250 MiB",
      measured: `${rssMib.toFixed(1)} MiB`,
      pass: Number.isFinite(rssMib) && rssMib <= 250,
    },
  ];
}

export function p50And95(values: number[]): string {
  return `${ms(percentile(values, 0.5))} / ${ms(percentile(values, 0.95))}`;
}

export function composerNotes({ composer, mention }: ComposerResults): Note[] {
  return [
    {
      scenario: "S11",
      name: "Blocks loaded in the typing chat",
      value: String(composer.loadedBlocks),
    },
    {
      scenario: "S11",
      name: "Keystroke → paint raw p50 / p95 (vsync wait included)",
      value: p50And95(raw(composer.keys)),
    },
    {
      scenario: "S11",
      name: "ArrowUp recall raw p50 / p95",
      value: p50And95(raw(composer.recall)),
    },
    {
      scenario: "S12",
      name: "Repo files / listing bytes",
      value: `${mention.files} / ${(mention.listingBytes / KIB).toFixed(0)} KiB`,
    },
    { scenario: "S12", name: "`@` warm p50 / p95", value: p50And95(raw(mention.warm)) },
    { scenario: "S12", name: "`@` cold runs", value: raw(mention.cold).map(ms).join(", ") },
  ];
}
