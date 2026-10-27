import { atMost, KIB, kib, type Gate } from "./bench-gate-builders.ts";
import { plainGate } from "./bench-gate-counts.ts";

/* raise on purpose in the PR that grows the main chunk */
export const MAIN_CHUNK_LIMIT_BYTES = 250 * KIB;

/* a zero read is a broken build, not a small chunk */
export function mainChunkGate(entryGzipBytes: number): Gate {
  return plainGate(
    "S1",
    "Main chunk, gzip (the entry file)",
    `≤ ${kib(MAIN_CHUNK_LIMIT_BYTES)}`,
    kib(entryGzipBytes),
    entryGzipBytes / KIB,
    entryGzipBytes > 0 && atMost(entryGzipBytes, MAIN_CHUNK_LIMIT_BYTES),
  );
}
