const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

function startOfDay(time: number): number {
  const date = new Date(time);

  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/* "just now", "4 min", "14:03", "Yesterday 14:03", "12 Oct"; null when unreadable */
export function messageTime(iso: string, now: number, locale?: string): string | null {
  const sent = Date.parse(iso);

  if (!Number.isFinite(sent)) {
    return null;
  }

  const ago = now - sent;

  /* a device clock behind the server reads as just now */
  if (ago < MINUTE) {
    return "just now";
  }

  if (ago < HOUR) {
    return `${Math.floor(ago / MINUTE)} min`;
  }

  const date = new Date(sent);
  const clock = date.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" });
  const days = Math.round((startOfDay(now) - startOfDay(sent)) / DAY);

  if (days <= 0) {
    return clock;
  }

  if (days === 1) {
    return `Yesterday ${clock}`;
  }

  const sameYear = date.getFullYear() === new Date(now).getFullYear();

  return date.toLocaleDateString(locale, {
    day: "numeric",
    month: "short",
    year: sameYear ? undefined : "numeric",
  });
}
