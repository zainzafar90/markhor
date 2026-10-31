import type { Schedule } from "../contract/schedule/schedule-plan-contract.ts";
import { describeWeekdays } from "./schedule-weekdays.ts";

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const ONCE_PATTERN = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}:\d{2})$/;

function describeEvery(minutes: number): string {
  if (minutes === 60) {
    return "Every hour";
  }

  if (minutes % 60 === 0) {
    return `Every ${minutes / 60} hours`;
  }

  return `Every ${minutes} minutes`;
}

function describeOnce(at: string): string {
  const found = ONCE_PATTERN.exec(at);
  const month = MONTHS[Number(found?.[2]) - 1];

  if (!found || month === undefined) {
    return `Once at ${at}`;
  }

  return `Once on ${month} ${Number(found[3])} at ${found[4]}`;
}

export function describeSchedule(schedule: Schedule, timeZone: string): string {
  switch (schedule.kind) {
    case "every": {
      return describeEvery(schedule.minutes);
    }
    case "once": {
      return `${describeOnce(schedule.at)} (${timeZone})`;
    }
    case "at_time": {
      return `${describeWeekdays(schedule.weekdays)} at ${schedule.time} (${timeZone})`;
    }
  }
}

function partsOf(iso: string, options: Intl.DateTimeFormatOptions): Map<string, string> | null {
  try {
    const format = new Intl.DateTimeFormat("en-GB", { ...options, hourCycle: "h23" });
    const parts = format.formatToParts(new Date(iso));

    return new Map(parts.map((part) => [part.type, part.value]));
  } catch (error) {
    if (error instanceof RangeError) {
      return null;
    }

    throw error;
  }
}

export function formatInstant(iso: string, timeZone: string): string {
  const parts = partsOf(iso, {
    timeZone,
    weekday: "short",
    day: "numeric",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
  });

  if (parts === null) {
    return iso;
  }

  const date = `${parts.get("weekday")} ${parts.get("day")} ${parts.get("month")}`;

  return `${date}, ${parts.get("hour")}:${parts.get("minute")}`;
}

export function formatClock(iso: string, timeZone?: string): string {
  const parts = partsOf(iso, { timeZone, hour: "2-digit", minute: "2-digit" });

  return parts === null ? iso : `${parts.get("hour")}:${parts.get("minute")}`;
}
