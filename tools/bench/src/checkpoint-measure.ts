import { lstat, readdir } from "node:fs/promises";
import { join } from "node:path";

const BLOCK_BYTES = 512;
/* tracing colours its fields when piped */
const ANSI = new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, "g");
const CAPTURED = /checkpoint captured .*kind=(Start|End) status=(\w+) .*elapsed_ms=(\d+)/;

export type Capture = { kind: "Start" | "End"; status: string; ms: number };

export type Footprint = { bytes: number; entries: number };

export function parseCaptures(lines: readonly string[]): Capture[] {
  return lines.flatMap((line) => {
    const match = CAPTURED.exec(line.replace(ANSI, ""));
    const [, kind, status, ms] = match ?? [];

    return kind === undefined || status === undefined || ms === undefined
      ? []
      : [{ kind: kind === "Start" ? "Start" : "End", status, ms: Number(ms) }];
  });
}

export async function footprint(dir: string): Promise<Footprint> {
  const found: Footprint = { bytes: 0, entries: 0 };

  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);

    if (entry.isDirectory()) {
      const inner = await footprint(path);

      found.bytes += inner.bytes;
      found.entries += inner.entries + 1;
    } else {
      found.bytes += (await lstat(path)).size;
      found.entries += 1;
    }
  }

  return found;
}

/* st_blocks is what du counts; size is what the bytes are */
export async function storeSize(dir: string): Promise<{ apparent: number; blocks: number }> {
  const total = { apparent: 0, blocks: 0 };

  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);

    if (entry.isDirectory()) {
      const inner = await storeSize(path);

      total.apparent += inner.apparent;
      total.blocks += inner.blocks;
    } else {
      const info = await lstat(path);

      total.apparent += info.size;
      total.blocks += info.blocks * BLOCK_BYTES;
    }
  }

  return total;
}
