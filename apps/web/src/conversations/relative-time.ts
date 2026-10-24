const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/* "now", "2m", "3h", "Tue", "Oct 12"; null when unreadable */
export function relativeTime(iso: string, now: number): string | null {
  const at = Date.parse(iso);

  if (!Number.isFinite(at)) {
    return null;
  }

  const ago = now - at;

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

export function exactTime(iso: string): string {
  const at = Date.parse(iso);

  if (!Number.isFinite(at)) {
    return iso;
  }

  return new Date(at).toLocaleString("en-US", { dateStyle: "medium", timeStyle: "short" });
}
