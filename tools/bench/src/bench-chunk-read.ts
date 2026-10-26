import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

import { chunkSizes, isChunkOf, type ChunkSizes } from "./bench-gate-counts.ts";
import { analyseFirstLoad } from "./bench-rich-bundle.ts";

/* S18: one feature's lazy chunks and the entry chunk of a built web app */
export async function readChunkSizes(prefix: string, webDir: string): Promise<ChunkSizes> {
  const assets = join(webDir, "assets");
  const names = (await readdir(assets)).filter((name) => isChunkOf(prefix, name)).toSorted();
  const chunks = await Promise.all(
    names.map(async (file) => ({
      file,
      gzipBytes: gzipSync(await readFile(join(assets, file))).length,
    })),
  );
  const first = await analyseFirstLoad(webDir);

  return chunkSizes(prefix, chunks, first.entryGzipBytes);
}
