export const DWELL_MS = 120;

export type Dwell = { enter(run: () => void): void; leave(): void };

export type Timers = {
  set(run: () => void, ms: number): number;
  clear(handle: number): void;
};

export function createDwell(timers: Timers, ms = DWELL_MS): Dwell {
  let handle: number | null = null;

  function leave(): void {
    if (handle !== null) {
      timers.clear(handle);
      handle = null;
    }
  }

  return {
    enter(run) {
      leave();
      handle = timers.set(() => {
        handle = null;
        run();
      }, ms);
    },
    leave,
  };
}
