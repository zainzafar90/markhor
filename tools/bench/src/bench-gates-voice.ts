import { KIB, atMost, ms, once, type Gate } from "./bench-gate-builders.ts";
import { plainGate, type ChunkSizes } from "./bench-gate-counts.ts";
import { isolationVerdict, type Isolation } from "./bench-lazy-isolation.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { VoiceResult } from "./scenario-voice.ts";

const SCENARIO = "S44";
const DERIVE_MS = 5;
const FIRST_WORD_MS = 400;
const CHUNK_LIMIT_BYTES = 20 * KIB;

/* literals only the lazy voice chunks carry */
export const VOICE_MARKERS = [
  "Pause that ends your turn",
  "The rest of this reply is on screen.",
] as const;

export type VoiceMeasured = VoiceResult & { chunks: ChunkSizes; isolation: Isolation };

export function check(name: string, ok: boolean, good: string, bad: string): Gate {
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

const spokenMarkup = (pieces: readonly string[]): boolean =>
  pieces.some((piece) => /```|\||https?:|\*\*|`/.test(piece));

const skipNoted = (pieces: readonly string[]): boolean =>
  pieces.some((piece) => /skipped|a table|mostly code/.test(piece));

/* speaker itself is a manual Mac run */
export function voiceGates(result: VoiceMeasured): Gate[] {
  const idle = result.idle.speaks + result.idle.listeners;
  const { chunks } = result;
  const isolation = isolationVerdict(result.isolation);
  /* few ms: a WebKit ratio is noise */
  const firstWord = percentile(result.firstWordMs, 0.95);

  return [
    once(
      SCENARIO,
      "Reply to speakable text, 50 KB Markdown, p50",
      `≤ ${DERIVE_MS} ms`,
      `${result.derive.p50Ms.toFixed(2)} ms (${result.derive.texts.length} pieces)`,
      result.derive.p50Ms,
      atMost(result.derive.p50Ms, DERIVE_MS),
    ),
    plainGate(
      SCENARIO,
      "Tap Read aloud to the first spoken word p95, page side with a fake voice",
      `≤ ${FIRST_WORD_MS} ms`,
      `${ms(firstWord)} (${result.firstWordMs.length} samples)`,
      firstWord,
      atMost(firstWord, FIRST_WORD_MS),
    ),
    plainGate(
      SCENARIO,
      "Voice calls or listeners alive while nothing is read",
      "0",
      String(idle),
      idle,
      idle === 0,
    ),
    check(
      "No code, table, link address or markup is spoken",
      !spokenMarkup(result.pieces) &&
        !spokenMarkup(result.derive.texts) &&
        result.pieces.length > 0 &&
        result.derive.texts.length > 0,
      "clean",
      "markup was spoken",
    ),
    check(
      "Skipped code and tables are announced",
      skipNoted(result.derive.texts),
      "announced",
      "not announced",
    ),
    check("Escape stops the voice", result.escapeStopped, "stopped", "kept talking"),
    check(
      "Every piece of a reply is spoken in order, then it ends",
      result.finishedCleanly,
      "ended",
      "hung",
    ),
    once(
      "S18",
      "Voice chunks, gzip",
      "≤ 20 KiB",
      `${(chunks.gzipBytes / KIB).toFixed(1)} KiB in ${chunks.files.length} files`,
      chunks.gzipBytes / KIB,
      atMost(chunks.gzipBytes, CHUNK_LIMIT_BYTES),
    ),
    check(
      "Voice code stays out of the first load",
      isolation.ok,
      "no voice string in the entry or its preloads",
      isolation.said,
    ),
  ];
}

export function voiceNotes(result: VoiceMeasured): Note[] {
  return [
    {
      scenario: SCENARIO,
      name: "Reply to speakable text raw p50 / p95",
      value: `${result.derive.p50Ms.toFixed(2)} / ${result.derive.p95Ms.toFixed(2)} ms`,
    },
    {
      scenario: SCENARIO,
      name: "Tap to first word raw p50 / p95",
      value: p50And95(result.firstWordMs),
    },
    {
      scenario: SCENARIO,
      name: "Method",
      value:
        "a fake shell voice answers at once, so only the page is timed. Turn end to first " +
        "word with the macOS voice (≤ 400 ms) and the real speaker are a manual run on the bundled app",
    },
  ];
}
