import { KIB, atMost, ms, once, type Gate } from "./bench-gate-builders.ts";
import { plainGate } from "./bench-gate-counts.ts";
import { p50And95, type Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { VoiceResult } from "./scenario-voice.ts";

const SCENARIO = "S44";
const DERIVE_MS = 5;
const FIRST_WORD_MS = 400;
const CHUNK_LIMIT_BYTES = 20 * KIB;
const MAIN_GROWTH_BYTES = 512;

/* entry chunk gzip bytes on main before read aloud landed */
export const MAIN_GZIP_BASELINE = 227_933;

export type VoiceChunks = { voiceGzipBytes: number; mainGzipBytes: number; files: string[] };

export type VoiceMeasured = VoiceResult & { chunks: VoiceChunks };

const VOICE_CHUNK = /^voice-[\w-]+\.(?:js|css)$/;

export function isVoiceChunk(name: string): boolean {
  return VOICE_CHUNK.test(name);
}

/* every voice chunk added up; none found means the build changed */
export function chunkSizesOf(
  chunks: readonly { file: string; gzipBytes: number }[],
  mainGzipBytes: number,
): VoiceChunks {
  if (chunks.length === 0) {
    throw new Error("no voice chunk in the web build; the size gate would pass on nothing");
  }

  return {
    voiceGzipBytes: chunks.reduce((sum, chunk) => sum + chunk.gzipBytes, 0),
    mainGzipBytes,
    files: chunks.map((chunk) => chunk.file),
  };
}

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

const spokenMarkup = (pieces: readonly string[]): boolean =>
  pieces.some((piece) => /```|\||https?:|\*\*|`/.test(piece));

const skipNoted = (pieces: readonly string[]): boolean =>
  pieces.some((piece) => /skipped|a table|mostly code/.test(piece));

/* S44 from the wave 5 voice spec; the speaker itself is a manual Mac run */
export function voiceGates(result: VoiceMeasured): Gate[] {
  const idle = result.idle.speaks + result.idle.listeners;
  const { chunks } = result;
  const growth = chunks.mainGzipBytes - MAIN_GZIP_BASELINE;
  /* the page side is a few ms, so a WebKit to Chrome ratio would only be noise */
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
      "Read aloud chunk, gzip",
      "≤ 20 KiB",
      `${(chunks.voiceGzipBytes / KIB).toFixed(1)} KiB in ${chunks.files.length} files`,
      chunks.voiceGzipBytes / KIB,
      atMost(chunks.voiceGzipBytes, CHUNK_LIMIT_BYTES),
    ),
    once(
      "S18",
      "Main bundle growth from read aloud, gzip",
      `≤ ${MAIN_GROWTH_BYTES} B over ${MAIN_GZIP_BASELINE} B`,
      `${growth >= 0 ? "+" : ""}${growth} B`,
      growth,
      atMost(growth, MAIN_GROWTH_BYTES),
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
