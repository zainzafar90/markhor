/* dev-only probe: event received → frame painted */
const received = new Map<string, number[]>();
const samples: number[] = [];
let enabled = false;
let blockRenders = 0;

export type LatencyStats = {
  count: number;
  p50: number;
  p95: number;
  max: number;
  blockRenders: number;
};

export function enablePaintLatency(): void {
  enabled = true;
}

/* counts block row renders, to prove one re-renders */
export function countBlockRender(): void {
  blockRenders += 1;
}

export function markReceived(blockId: string): void {
  if (!enabled) {
    return;
  }

  const queue = received.get(blockId) ?? [];

  queue.push(performance.now());
  received.set(blockId, queue);
}

/* call after React commits the block's new text */
export function markCommitted(blockId: string): void {
  const pending = received.get(blockId);

  if (!enabled || !pending || pending.length === 0) {
    return;
  }

  received.delete(blockId);
  requestAnimationFrame(() => {
    const channel = new MessageChannel();

    channel.port1.addEventListener(
      "message",
      () => {
        const painted = performance.now();

        pending.forEach((start) => samples.push(painted - start));
        channel.port1.close();
      },
      { once: true },
    );
    channel.port1.start();
    channel.port2.postMessage(null);
  });
}

function percentile(sorted: readonly number[], fraction: number): number {
  return sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * fraction))] ?? 0;
}

export function latencyStats(): LatencyStats {
  const sorted = samples.toSorted((left, right) => left - right);

  return {
    count: sorted.length,
    p50: percentile(sorted, 0.5),
    p95: percentile(sorted, 0.95),
    max: sorted.at(-1) ?? 0,
    blockRenders,
  };
}

export function resetPaintLatency(): void {
  samples.length = 0;
  blockRenders = 0;
  received.clear();
}
