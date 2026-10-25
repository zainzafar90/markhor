const MINUTE = 60_000;
/* lands just past the boundary, so the label has rolled over */
const SLACK_MS = 50;

export type TickClock = {
  now(): number;
  setTimer(run: () => void, ms: number): number;
  clearTimer(id: number): void;
};

export type MinuteTick = { subscribe(listener: () => void): () => void };

/* one timer for every visible row; none while no row listens */
export function createMinuteTick(clock: TickClock): MinuteTick {
  const listeners = new Set<() => void>();
  let timer: number | null = null;

  function arm(): void {
    timer = clock.setTimer(
      () => {
        listeners.forEach((listener) => listener());
        arm();
      },
      MINUTE - (clock.now() % MINUTE) + SLACK_MS,
    );
  }

  return {
    subscribe(listener) {
      listeners.add(listener);

      if (timer === null) {
        arm();
      }

      return () => {
        listeners.delete(listener);

        if (listeners.size === 0 && timer !== null) {
          clock.clearTimer(timer);
          timer = null;
        }
      };
    },
  };
}

export const browserMinuteTick: MinuteTick = createMinuteTick({
  now: () => Date.now(),
  setTimer: (run, ms) => window.setTimeout(run, ms),
  clearTimer: (id) => window.clearTimeout(id),
});
