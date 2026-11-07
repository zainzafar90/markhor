import { formatElapsed } from "../run/transcript-run-clock.ts";

const REMEMBERED_ROWS = 500;

/* 12s, 1m 3s; the row already says Running */
export function runningText(startedAt: number, now: number): string {
  return formatElapsed(now - startedAt);
}

export type ToolStartClock = {
  /* first sight wins; remounts keep it */
  begin(key: string, now: number): number;
};

export function createToolStartClock(): ToolStartClock {
  const started = new Map<string, number>();

  return {
    begin(key, now) {
      const known = started.get(key);

      if (known !== undefined) {
        return known;
      }

      started.set(key, now);

      const oldest = started.keys().next().value;

      if (started.size > REMEMBERED_ROWS && oldest !== undefined) {
        started.delete(oldest);
      }

      return now;
    },
  };
}

/* one per page; never persisted */
export const toolStartClock = createToolStartClock();
