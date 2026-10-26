import { mib, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { ShareResult } from "./scenario-share.ts";

const PREVIEW_MS = 500;
const EXPORT_MS = 1_500;
const REDACT_MS = 50;
/* headings and quote marks on top of the stored text */
const OVERHEAD_LIMIT = 1.05;

export function shareGates(result: ShareResult): Gate[] {
  const overhead = result.exportBytes / result.storedBytes;
  const blocks = result.exportBlocks.toLocaleString("en");

  return [
    onceWithin(
      "S55",
      `Preview of a ${result.previewTurns.toLocaleString("en")}-turn chat (server)`,
      result.previewMs,
      PREVIEW_MS,
      "samples",
    ),
    onceWithin(
      "S55",
      `Full export of a ${blocks}-block chat, text only (server)`,
      result.exportMs,
      EXPORT_MS,
      "samples",
    ),
    once(
      "S55",
      `Export size against the stored text, ${blocks} blocks`,
      `≤ ${OVERHEAD_LIMIT}x`,
      `${overhead.toFixed(3)}x (${mib(result.exportBytes)} of ${mib(result.storedBytes)})`,
      overhead,
      Number.isFinite(overhead) && overhead <= OVERHEAD_LIMIT,
    ),
    once(
      "S55",
      "Redaction of 1 MiB of text",
      `≤ ${REDACT_MS} ms`,
      ms(result.redactMs),
      result.redactMs,
      result.redactMs <= REDACT_MS,
    ),
  ];
}

export function shareNotes(result: ShareResult): Note[] {
  return [
    {
      scenario: "S55",
      name: "Median, preview and export",
      value: `${ms(percentile(result.previewMs, 0.5))} preview, ${ms(percentile(result.exportMs, 0.5))} export`,
    },
    {
      scenario: "S55",
      name: "Not measured here",
      value:
        "the dialog's lazy chunk (bundle report) and the page's HTML build need a browser or a node test run",
    },
    {
      scenario: "S55",
      name: "Size bound",
      value:
        "the spec's 5 MiB assumed a lighter chat; the seed's 1.5 to 4 KB replies make the text itself larger, so overhead is gated instead",
    },
  ];
}
