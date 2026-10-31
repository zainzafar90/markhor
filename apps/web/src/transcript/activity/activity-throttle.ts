/* above 250 ms: jitter cannot add a write */
export const LABEL_GAP_MS = 260;

export type Throttle = { call(): void; cancel(): void };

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
