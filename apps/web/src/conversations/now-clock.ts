export type ClockEnvironment = {
  now(): number;
  every(run: () => void, ms: number): () => void;
  visible(): boolean;
  /* returns how to stop listening */
  onShown(run: () => void): () => void;
};

export type NowClock = {
  subscribe(listener: () => void): () => void;
  get(): number;
};

/* ticks only while the page shows, and once when it returns */
export function createNowClock(intervalMs: number, env: ClockEnvironment): NowClock {
  const listeners = new Set<() => void>();
  let value = env.now();
  let stop: (() => void) | null = null;

  function refresh(): void {
    value = env.now();
    listeners.forEach((listener) => listener());
  }

  function tick(): void {
    if (env.visible()) {
      refresh();
    }
  }

  function start(): void {
    value = env.now();

    const stopTimer = env.every(tick, intervalMs);
    const stopShown = env.onShown(refresh);

    stop = () => {
      stopTimer();
      stopShown();
    };
  }

  return {
    get: () => value,
    subscribe(listener) {
      if (listeners.size === 0) {
        start();
      }

      listeners.add(listener);

      return () => {
        listeners.delete(listener);

        if (listeners.size === 0) {
          stop?.();
          stop = null;
        }
      };
    },
  };
}
