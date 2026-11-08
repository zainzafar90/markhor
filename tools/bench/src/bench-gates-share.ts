import { kib, mib, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { ShareResult } from "./scenario-share.ts";

const PREVIEW_MS = 500;
const EXPORT_MS = 1_500;
const REDACT_MS = 50;
const CHUNK_GZIP_LIMIT = 20 * 1024;
const OVERHEAD_LIMIT = 1.05;
const EXPORT_BYTES_LIMIT = 5 * 1024 * 1024;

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
      `Export size, ${blocks} blocks`,
      "≤ 5 MiB",
      mib(result.exportBytes),
      result.exportBytes,
      result.exportBytes > 0 && result.exportBytes <= EXPORT_BYTES_LIMIT,
    ),
    once(
      "S55",
      "Redaction of 1 MiB of text",
      `≤ ${REDACT_MS} ms`,
      ms(result.redactMs),
      result.redactMs,
      result.redactMs <= REDACT_MS,
    ),
    once(
      "S55",
      "Share dialog chunk, gzip",
      "≤ 20 KiB",
      kib(result.chunkGzipBytes),
      result.chunkGzipBytes,
      result.chunkGzipBytes <= CHUNK_GZIP_LIMIT,
    ),
    once(
      "S55",
      "Share dialog code in the first load",
      "none (0 cost when unused)",
      result.firstLoadHasDialog ? "present" : "none",
      Number(result.firstLoadHasDialog),
      !result.firstLoadHasDialog,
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
      name: "Page builder chunk, gzip",
      value: `${kib(result.builderGzipBytes)}, loaded on the first HTML preview (it holds the Markdown parser)`,
    },
    {
      scenario: "S55",
      name: "Not measured here",
      value: "the page's HTML build is covered by node tests, not timed here",
    },
    {
      scenario: "S55",
      name: "Size bound",
      value: "the export seed uses short replies (seed-history --lean) so 10,000 blocks fit 5 MiB",
    },
  ];
}
