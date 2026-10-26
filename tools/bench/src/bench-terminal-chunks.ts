import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

import { chunkSizesOf, isTerminalChunk, type ChunkSizes } from "./bench-gates-terminal.ts";
import { analyseFirstLoad } from "./bench-rich-bundle.ts";

/* S18: the lazy terminal chunks and the entry chunk of a built web app */
export async function measureChunks(webDir: string): Promise<ChunkSizes> {
  const assets = join(webDir, "assets");
  const names = (await readdir(assets)).filter(isTerminalChunk).toSorted();
  const chunks = await Promise.all(
    names.map(async (file) => ({
      file,
      gzipBytes: gzipSync(await readFile(join(assets, file))).length,
    })),
  );
  const first = await analyseFirstLoad(webDir);

  return chunkSizesOf(chunks, first.entryGzipBytes);
}
