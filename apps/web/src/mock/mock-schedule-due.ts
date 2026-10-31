import type { Schedule } from "../contract/schedule/schedule-plan-contract.ts";

const MINUTE_MS = 60_000;
const LOOKAHEAD_DAYS = 8;

type Wall = { year: number; month: number; day: number; hour: number; minute: number };

function iso(ms: number): string {
  return new Date(ms).toISOString().replace(/\.\d{3}Z$/, "Z");
}

function wallOf(ms: number, timeZone: string): Wall {
  const format = new Intl.DateTimeFormat("en-GB", {
    timeZone,
    hourCycle: "h23",
    year: "numeric",
    month: "numeric",
    day: "numeric",
    hour: "numeric",
    minute: "numeric",
  });
  const parts = new Map(format.formatToParts(new Date(ms)).map((part) => [part.type, part.value]));
  const read = (type: Intl.DateTimeFormatPartTypes): number => Number(parts.get(type));

  return {
    year: read("year"),
    month: read("month"),
    day: read("day"),
    hour: read("hour"),
    minute: read("minute"),
  };
}

function offsetMs(ms: number, timeZone: string): number {
  const wall = wallOf(ms, timeZone);
  const asUtc = Date.UTC(wall.year, wall.month - 1, wall.day, wall.hour, wall.minute);

  return asUtc - (ms - (ms % MINUTE_MS));
}

function instantOf(wall: Wall, timeZone: string): number {
  const guess = Date.UTC(wall.year, wall.month - 1, wall.day, wall.hour, wall.minute);
  const first = guess - offsetMs(guess, timeZone);

  return guess - offsetMs(first, timeZone);
}

function nextAtTime(
  time: string,
  weekdays: readonly number[],
  timeZone: string,
  nowMs: number,
): string | null {
  const [hour = 0, minute = 0] = time.split(":").map(Number);
  const today = wallOf(nowMs, timeZone);

  for (let offset = 0; offset < LOOKAHEAD_DAYS; offset += 1) {
    const day = new Date(Date.UTC(today.year, today.month - 1, today.day + offset));
    const allowed = weekdays.length === 0 || weekdays.includes(day.getUTCDay());
    const wall = {
      year: day.getUTCFullYear(),
      month: day.getUTCMonth() + 1,
      day: day.getUTCDate(),
      hour,
      minute,
    };
    const due = instantOf(wall, timeZone);

    if (allowed && due > nowMs) {
      return iso(due);
    }
  }

  return null;
}

function nextOnce(at: string, timeZone: string, nowMs: number): string | null {
  const [date = "", time = ""] = at.split("T");
  const [year = 0, month = 1, day = 1] = date.split("-").map(Number);
  const [hour = 0, minute = 0] = time.split(":").map(Number);
  const due = instantOf({ year, month, day, hour, minute }, timeZone);

  return due > nowMs ? iso(due) : null;
}

export function nextDueAt(schedule: Schedule, timeZone: string, nowMs: number): string | null {
  switch (schedule.kind) {
    case "every": {
      return iso(nowMs + schedule.minutes * MINUTE_MS);
    }
    case "once": {
      return nextOnce(schedule.at, timeZone, nowMs);
    }
    case "at_time": {
      return nextAtTime(schedule.time, schedule.weekdays, timeZone, nowMs);
    }
  }
}
