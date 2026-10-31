/* over 250 ms so timer jitter cannot add a fifth write */
export const LABEL_GAP_MS = 260;

export type Throttle = { call(): void; cancel(): void };

/* runs at once after quiet, then at most once per gap */
export function createThrottle(run: () => void, gapMs: number): Throttle {
  let last = Number.NEGATIVE_INFINITY;
  let timer: ReturnType<typeof setTimeout> | null = null;

  function fire(): void {
    timer = null;

    const early = last + gapMs - Date.now();

    if (early > 0) {
      timer = setTimeout(fire, early);
      return;
    }

    last = Date.now();
    run();
  }

  return {
    call() {
      if (timer !== null) {
        return;
      }

      const wait = last + gapMs - Date.now();

      if (wait <= 0) {
        fire();
        return;
      }

      timer = setTimeout(fire, wait);
    },
    cancel() {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
    },
  };
}
