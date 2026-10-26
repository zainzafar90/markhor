/* nearest rank, same as crates/server test-seed p95 */
export function percentile(samples: readonly number[], fraction: number): number {
  if (samples.length === 0) {
    return Number.NaN;
  }

  const sorted = samples.toSorted((left, right) => left - right);

  return sorted[Math.ceil(sorted.length * fraction) - 1] ?? Number.NaN;
}

export function mean(samples: readonly number[]): number {
  if (samples.length === 0) {
    return Number.NaN;
  }

  return samples.reduce((sum, value) => sum + value, 0) / samples.length;
}

export function max(samples: readonly number[]): number {
  return samples.length === 0 ? Number.NaN : Math.max(...samples);
}

export function growthPercent(before: number, after: number): number {
  return ((after - before) / before) * 100;
}

/* one run after another, never at once */
export async function repeat<T>(runs: number, one: (run: number) => Promise<T>): Promise<T[]> {
  const samples: T[] = [];

  for (let run = 0; run < runs; run += 1) {
    samples.push(await one(run));
  }

  return samples;
}

/* ms the work took to settle */
export async function timed(work: () => Promise<unknown>): Promise<number> {
  const started = performance.now();

  await work();

  return performance.now() - started;
}

export function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export async function waitUntil(
  check: () => Promise<boolean>,
  timeoutMs: number,
  what: string,
  pollMs = 100,
): Promise<void> {
  const deadline = Date.now() + timeoutMs;

  while (!(await check())) {
    if (Date.now() > deadline) {
      throw new Error(`timed out after ${timeoutMs} ms waiting for ${what}`);
    }

    await sleep(pollMs);
  }
}

/* null when work succeeds, else why it failed */
export async function failureOf(work: Promise<unknown>): Promise<string | null> {
  try {
    await work;

    return null;
  } catch (error) {
    return error instanceof Error ? (error.message.split("\n")[0] ?? error.message) : String(error);
  }
}
