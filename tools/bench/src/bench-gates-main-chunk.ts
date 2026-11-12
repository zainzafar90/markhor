import { atMost, KIB, kib, type Gate } from "./bench-gate-builders.ts";
import { plainGate } from "./bench-gate-counts.ts";

/* raise only in the PR growing it */
export const MAIN_CHUNK_LIMIT_BYTES = 250 * KIB;

/* zero read means broken build */
export function mainChunkGate(entryGzipBytes: number): Gate {
  const gate = plainGate(
    "S1",
    "Main chunk, gzip (the entry file)",
    `≤ ${kib(MAIN_CHUNK_LIMIT_BYTES)}`,
    kib(entryGzipBytes),
    entryGzipBytes / KIB,
    entryGzipBytes > 0 && atMost(entryGzipBytes, MAIN_CHUNK_LIMIT_BYTES),
  );

  return entryGzipBytes > 0 ? { ...gate, limit: MAIN_CHUNK_LIMIT_BYTES / KIB } : gate;
}
