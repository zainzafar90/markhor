export const AWAY_AFTER_MS = 30 * 60 * 1000;

export type AwayInterval = { since: number; until: number };

export type AwayClock = {
  lastInputAt: number;
  hiddenAt: number | null;
  interval: AwayInterval | null;
};

export type AwayReturn = { clock: AwayClock; since: number | null };

export function startClock(now: number): AwayClock {
  return { lastInputAt: now, hiddenAt: null, interval: null };
}

/* the earliest start that ran 30 minutes or more; null: not away */
export function awaySince(clock: AwayClock, now: number): number | null {
  const starts = [clock.lastInputAt, clock.hiddenAt].filter(
    (start): start is number => start !== null && now - start >= AWAY_AFTER_MS,
  );

  return starts.length === 0 ? null : Math.min(...starts);
}

/* input or the page showing again ends the away */
export function comeBack(clock: AwayClock, now: number): AwayReturn {
  const since = awaySince(clock, now);
  const interval = since === null ? clock.interval : { since, until: now };

  return { clock: { ...startClock(now), interval }, since };
}

export function hide(clock: AwayClock, now: number): AwayClock {
  return clock.hiddenAt === null ? { ...clock, hiddenAt: now } : clock;
}

/* 134 minutes reads 2h 14m */
export function awayLabel(since: number, endedAt: number): string {
  const total = Math.max(0, Math.floor((endedAt - since) / 60_000));
  const hours = Math.floor(total / 60);
  const minutes = total % 60;

  if (hours === 0) {
    return `${minutes}m`;
  }

  return `${hours}h ${String(minutes).padStart(2, "0")}m`;
}

function twoDigits(value: number): string {
  return String(value).padStart(2, "0");
}

/* local 24-hour time, 01:27 */
export function sinceLabel(since: number): string {
  const at = new Date(since);

  return `${twoDigits(at.getHours())}:${twoDigits(at.getMinutes())}`;
}

/* "1h 52m ago"; under a minute reads just now */
export function agoLabel(at: number, now: number): string {
  const label = awayLabel(at, now);

  return label === "0m" ? "just now" : `${label} ago`;
}
