import { sleep } from "./bench-stats.ts";

export type Series = { first: number; peak: number; last: number; count: number };

/* null before any good sample */
export function summarize(samples: readonly number[]): Series | null {
  const [first] = samples;
  const last = samples.at(-1);

  if (first === undefined || last === undefined) {
    return null;
  }

  return { first, peak: Math.max(...samples), last, count: samples.length };
}

export type Sampler = { stop(): Promise<Series | null> };

/* one read at a time; a failed read is logged and skipped */
export function sampleEvery(
  name: string,
  read: () => Promise<number>,
  intervalMs: number,
): Sampler {
  const samples: number[] = [];
  let running = true;
  const loop = (async () => {
    while (running) {
      try {
        samples.push(await read());
      } catch (error) {
        console.error(`bench: ${name} sample failed: ${String(error).slice(0, 200)}`);
      }

      await sleep(intervalMs);
    }
  })();

  return {
    async stop() {
      running = false;
      await loop;

      return summarize(samples);
    },
  };
}
