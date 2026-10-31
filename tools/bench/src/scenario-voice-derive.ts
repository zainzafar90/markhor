import { parseMarkdown } from "../../../apps/web/src/markdown/parse/markdown-parse.ts";
import { speakableBlock, speakableReply } from "../../../apps/web/src/voice/voice-speakable.ts";
import { percentile } from "./bench-stats.ts";

const SOURCE_BYTES = 50_000;
const RUNS = 40;
const UNIT =
  "Some **prose** with [a link](https://example.com) and `src/a/b.ts`.\n\n" +
  "```ts\nlet a = 1;\n```\n\n| a |\n|---|\n| 1 |\n\n- x\n- y\n\n";

export type DeriveResult = { p50Ms: number; p95Ms: number; texts: string[] };

function fiftyKilobytes(): string {
  let source = "";

  while (source.length < SOURCE_BYTES) {
    source += UNIT;
  }

  return source;
}

/* the parsed tree is already on screen, so only the walk is timed */
export function runVoiceDerive(): DeriveResult {
  const doc = parseMarkdown(fiftyKilobytes(), false);
  const samples: number[] = [];
  let texts: string[] = [];

  for (let run = 0; run <= RUNS; run += 1) {
    const start = performance.now();
    const spoken = speakableReply([speakableBlock(doc, "bench")]);
    const took = performance.now() - start;

    texts = spoken.map((piece) => piece.text);

    /* the first pass warms the engine */
    if (run > 0) {
      samples.push(took);
    }
  }

  return { p50Ms: percentile(samples, 0.5), p95Ms: percentile(samples, 0.95), texts };
}
