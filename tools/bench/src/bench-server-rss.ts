import { execFile } from "node:child_process";
import { promisify } from "node:util";

const run = promisify(execFile);

/* resident set size in KiB, from ps */
export async function sampleRssKib(pid: number): Promise<number> {
  const { stdout } = await run("ps", ["-o", "rss=", "-p", String(pid)]);
  const kib = Number(stdout.trim());

  if (!Number.isFinite(kib) || kib <= 0) {
    throw new Error(`ps returned no RSS for pid ${pid}: ${stdout}`);
  }

  return kib;
}

export type RssSampler = { stop(): number[] };

export function sampleRssEvery(pid: number, intervalMs: number): RssSampler {
  const samples: number[] = [];
  const timer = setInterval(() => {
    sampleRssKib(pid).then(
      (kib) => samples.push(kib),
      (error: unknown) => console.error("bench: RSS sample failed", error),
    );
  }, intervalMs);

  return {
    stop() {
      clearInterval(timer);
      return samples;
    },
  };
}
