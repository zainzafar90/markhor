import { KIB, ms, rssGate, within, worstWithin, type Gate } from "./bench-gate-builders.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import type { KeyPaint } from "./page-composer.ts";
import type { ComposerResult } from "./scenario-composer.ts";
import type { MentionResult } from "./scenario-mention.ts";

export type ComposerResults = { composer: ComposerResult; mention: MentionResult };

const raw = (samples: readonly KeyPaint[]): number[] => samples.map((sample) => sample.rawMs);
const aligned = (samples: readonly KeyPaint[]): number[] =>
  samples.map((sample) => sample.alignedMs);

/* S11 and S12 from the wave 2 composer spec */
export function composerGates({ composer, mention }: ComposerResults): Gate[] {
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
    worstWithin("S12", "`@` first query → rows, cold index, worst run", raw(mention.cold), 500),
    {
      scenario: "S12",
      name: "File-list requests during warm queries",
      target: "0",
      measured: String(mention.warmRequests),
      value: mention.warmRequests,
      kind: "plain",
      pass: mention.warmRequests === 0,
    },
    {
      scenario: "S12",
      name: "Cut results say so",
      target: "a note",
      measured: mention.cutNote ?? "none",
      value: mention.cutNote === null ? 0 : 1,
      kind: "plain",
      pass: mention.cutNote !== null && mention.cutNote.trim() !== "",
    },
    rssGate("S12", "Server RSS with an `@` listing", mention.rssKib),
  ];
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
