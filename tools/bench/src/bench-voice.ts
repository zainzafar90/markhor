import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

import { runOf, type Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import {
  chunkSizesOf,
  isVoiceChunk,
  voiceGates,
  voiceNotes,
  type VoiceChunks,
} from "./bench-gates-voice.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { analyseFirstLoad } from "./bench-rich-bundle.ts";
import { runVoice } from "./scenario-voice.ts";
import { runVoiceDerive } from "./scenario-voice-derive.ts";

const READS_FULL = 30;
const READS_QUICK = 10;

/* S18: the lazy read aloud chunk and the entry chunk of a built web app */
async function measureChunks(webDir: string): Promise<VoiceChunks> {
  const assets = join(webDir, "assets");
  const names = (await readdir(assets)).filter(isVoiceChunk).toSorted();
  const chunks = await Promise.all(
    names.map(async (file) => ({
      file,
      gzipBytes: gzipSync(await readFile(join(assets, file))).length,
    })),
  );
  const first = await analyseFirstLoad(webDir);

  return chunkSizesOf(chunks, first.entryGzipBytes);
}

/* S44: the derive and sizes run once; the page side runs on each engine */
export async function voiceRun({
  lanes,
  artifacts,
  live,
  quick,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S44 voice, read aloud with a fake app voice");

  const derive = runVoiceDerive();
  const chunks = await measureChunks(artifacts.webDir);
  const outcomes = await eachEngine(lanes, (browser) =>
    runVoice(browser, live, quick ? READS_QUICK : READS_FULL),
  );
  const runs: PerEngine<Run> = new Map();

  for (const [engine, outcome] of outcomes) {
    if (!outcome.ok) {
      runs.set(engine, outcome);
      continue;
    }

    const measured = { ...outcome.value, derive, chunks };

    runs.set(engine, {
      ok: true,
      value: runOf(voiceGates(measured), voiceNotes(measured), measured),
    });
  }

  return runs;
}
