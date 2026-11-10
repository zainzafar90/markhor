const MINUTE_MS = 60 * 1000;
const DAYS = [
  "sunday",
  "monday",
  "tuesday",
  "wednesday",
  "thursday",
  "friday",
  "saturday",
] as const;
const DAY_PATTERN = "today|tomorrow|[a-z]{3,9}";
const AT_TOKEN = new RegExp(`^(${DAY_PATTERN})\\s+([01]?\\d|2[0-3]):([0-5]\\d)$`, "i");

export type SnoozeDay = "today" | "tomorrow" | (typeof DAYS)[number];

/* weekday means its next one */
export type SnoozeSpec =
  | { kind: "after"; minutes: number }
  | { kind: "at"; day: SnoozeDay; time: string };

export type ResolvedSnooze = { id: string; label: string; until: string };

function plural(count: number, unit: string): string {
  return `${count} ${unit}${count === 1 ? "" : "s"}`;
}

export function durationLabel(minutes: number): string {
  if (minutes % 1440 === 0) {
    return plural(minutes / 1440, "day");
  }

  return minutes % 60 === 0 ? plural(minutes / 60, "hour") : plural(minutes, "minute");
}

export function specId(spec: SnoozeSpec): string {
  return spec.kind === "after" ? `after:${spec.minutes}` : `at:${spec.day}:${spec.time}`;
}

/* accepts mon or monday; null: not a day */
export function dayFromWord(word: string): SnoozeDay | null {
  const lower = word.toLowerCase();

  if (lower === "today" || lower === "tomorrow") {
    return lower;
  }

  return DAYS.find((day) => lower.length >= 3 && day.startsWith(lower)) ?? null;
}

/* null: not a day and time */
export function parseAtToken(token: string): SnoozeSpec | null {
  const match = AT_TOKEN.exec(token.trim());
  const day = match === null ? null : dayFromWord(match[1] ?? "");

  if (match === null || day === null) {
    return null;
  }

  return { kind: "at", day, time: `${(match[2] ?? "").padStart(2, "0")}:${match[3] ?? "00"}` };
}

function daysAhead(day: SnoozeDay, now: Date): number {
  if (day === "today") {
    return 0;
  }

  if (day === "tomorrow") {
    return 1;
  }

  return (DAYS.indexOf(day) - now.getDay() + 7) % 7 || 7;
}

function atLabel(day: SnoozeDay, time: string): string {
  const name = day.charAt(0).toUpperCase() + day.slice(1);

  return day === "today" || day === "tomorrow"
    ? `Snooze until ${day} ${time}`
    : `Snooze until ${name} ${time}`;
}

/* null: a today time that has passed */
export function resolveSpec(spec: SnoozeSpec, nowMs: number): ResolvedSnooze | null {
  if (spec.kind === "after") {
    const until = new Date(nowMs + spec.minutes * MINUTE_MS).toISOString();

    return { id: specId(spec), label: `Snooze for ${durationLabel(spec.minutes)}`, until };
  }

  const now = new Date(nowMs);
  const wake = new Date(nowMs);
  const [hours, minutes] = spec.time.split(":").map(Number);

  wake.setDate(now.getDate() + daysAhead(spec.day, now));
  wake.setHours(hours ?? 0, minutes ?? 0, 0, 0);

  if (wake.getTime() <= nowMs) {
    return null;
  }

  return { id: specId(spec), label: atLabel(spec.day, spec.time), until: wake.toISOString() };
}

/* soonest first; one row per wake minute */
export function snoozeMenu(specs: readonly SnoozeSpec[], nowMs: number): ResolvedSnooze[] {
  const minuteOf = (item: ResolvedSnooze): number => Math.floor(Date.parse(item.until) / MINUTE_MS);
  const seen = new Set<number>();

  return specs
    .flatMap((spec) => resolveSpec(spec, nowMs) ?? [])
    .toSorted((left, right) => minuteOf(left) - minuteOf(right))
    .filter((item) => {
      const minute = minuteOf(item);

      return seen.has(minute) ? false : (seen.add(minute), true);
    });
}

/* the deadline at click time, not render time */
export function snoozeUntilNow(
  specs: readonly SnoozeSpec[],
  item: ResolvedSnooze,
  nowMs: number,
): string {
  const spec = specs.find((candidate) => specId(candidate) === item.id);

  return (spec && resolveSpec(spec, nowMs)?.until) ?? item.until;
}
