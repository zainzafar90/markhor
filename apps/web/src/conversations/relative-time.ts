import { clockLabel, timestampSetting, type TimestampFormat } from "../feel/feel-timestamp.ts";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

export function relativeTime(
  iso: string,
  now: number,
  format: TimestampFormat = "relative",
): string | null {
  const at = Date.parse(iso);

  if (!Number.isFinite(at)) {
    return null;
  }

  const ago = now - at;

  if (format !== "relative" && ago < DAY && ago >= 0) {
    return clockLabel(new Date(at), format);
  }

  if (ago < MINUTE) {
    return "now";
  }

  if (ago < HOUR) {
    return `${Math.floor(ago / MINUTE)}m`;
  }

  if (ago < DAY) {
    return `${Math.floor(ago / HOUR)}h`;
  }

  const date = new Date(at);

  if (ago < 6 * DAY) {
    return date.toLocaleDateString("en-US", { weekday: "short" });
  }

  const sameYear = date.getFullYear() === new Date(now).getFullYear();

  return date.toLocaleDateString("en-US", {
    month: "short",
    day: "numeric",
    year: sameYear ? undefined : "numeric",
  });
}

export function exactTime(iso: string, format: TimestampFormat = timestampSetting.get()): string {
  const at = Date.parse(iso);

  if (!Number.isFinite(at)) {
    return iso;
  }

  const options: Intl.DateTimeFormatOptions = { dateStyle: "medium", timeStyle: "short" };

  if (format === "12h") {
    options.hour12 = true;
  }

  if (format === "24h") {
    options.hourCycle = "h23";
  }

  return new Date(at).toLocaleString("en-US", options);
}
