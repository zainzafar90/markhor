type NavigationClock = { now(): number; wait(ms: number): Promise<void> };

/* webkit allows 100 history updates per ten seconds */
const HISTORY_WINDOW_MS = 10_000;
const SAMPLE_BURST = 80;

export function navigationPace(clock: NavigationClock): () => Promise<void> {
  let started = clock.now();
  let samples = 0;

  return async () => {
    if (samples === SAMPLE_BURST) {
      const remaining = HISTORY_WINDOW_MS - (clock.now() - started);

      if (remaining > 0) {
        await clock.wait(remaining);
      }

      started = clock.now();
      samples = 0;
    }

    samples += 1;
  };
}
