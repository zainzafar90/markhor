const LOCAL_VALUE = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})$/;

function pad(value: number): string {
  return String(value).padStart(2, "0");
}

/* the datetime-local value for a moment, local time */
export function localInputValue(ms: number): string {
  const date = new Date(ms);

  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/* a datetime-local value to an ISO wake time; null: not a future time */
export function customSnoozeUntil(value: string, nowMs: number): string | null {
  const match = LOCAL_VALUE.exec(value);

  if (match === null) {
    return null;
  }

  const [year, month, day, hours, minutes] = match.slice(1).map(Number);
  const wake = new Date(year ?? 0, (month ?? 1) - 1, day ?? 1, hours ?? 0, minutes ?? 0);

  /* rejects rolled-over dates and skipped DST times */
  if (localInputValue(wake.getTime()) !== value || wake.getTime() <= nowMs) {
    return null;
  }

  return wake.toISOString();
}
