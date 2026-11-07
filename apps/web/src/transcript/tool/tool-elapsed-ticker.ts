export type TickerEnv = {
  every(run: () => void, ms: number): () => void;
  hidden(): boolean;
  now(): number;
  onVisibility(run: () => void): () => void;
};

export type Ticker = {
  subscribe(listener: () => void): () => void;
  /* time of the latest tick */
  snapshot(): number;
};

const BROWSER_ENV: TickerEnv = {
  every(run, ms) {
    const timer = window.setInterval(run, ms);

    return () => window.clearInterval(timer);
  },
  hidden: () => document.hidden,
  now: () => Date.now(),
  onVisibility(run) {
    document.addEventListener("visibilitychange", run);

    return () => document.removeEventListener("visibilitychange", run);
  },
};

/* one shared interval; idle when hidden */
export function createTicker(env: TickerEnv, ms = 1_000): Ticker {
  const listeners = new Set<() => void>();
  let last = env.now();
  let stopTimer: (() => void) | null = null;
  let stopVisibility: (() => void) | null = null;

  function tick(): void {
    last = env.now();
    listeners.forEach((listener) => listener());
  }

  function sync(): void {
    const wanted = listeners.size > 0 && !env.hidden();

    if (wanted && stopTimer === null) {
      tick();
      stopTimer = env.every(tick, ms);
    } else if (!wanted && stopTimer !== null) {
      stopTimer();
      stopTimer = null;
    }
  }

  return {
    snapshot: () => last,
    subscribe(listener) {
      listeners.add(listener);
      stopVisibility ??= env.onVisibility(sync);
      sync();

      return () => {
        listeners.delete(listener);

        if (listeners.size === 0) {
          stopVisibility?.();
          stopVisibility = null;
          sync();
        }
      };
    },
  };
}

export const toolTicker = createTicker(BROWSER_ENV);
