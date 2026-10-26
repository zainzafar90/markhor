/* 0 is Sunday, as the server counts */
export const WEEKDAY_NAMES = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] as const;

/* chips read Monday first */
export const WEEKDAY_ORDER = [1, 2, 3, 4, 5, 6, 0] as const;

function weekOrder(days: readonly number[]): number[] {
  return WEEKDAY_ORDER.filter((day) => days.includes(day));
}

export function toggleWeekday(days: readonly number[], day: number): number[] {
  if (days.includes(day)) {
    return days.filter((each) => each !== day);
  }

  return [...days, day].toSorted((left, right) => left - right);
}

export function describeWeekdays(days: readonly number[]): string {
  const ordered = weekOrder(days);

  if (ordered.length === 0 || ordered.length === 7) {
    return "Every day";
  }

  if (ordered.join() === "1,2,3,4,5") {
    return "Weekdays";
  }

  if (ordered.join() === "6,0") {
    return "Weekends";
  }

  return ordered.map((day) => WEEKDAY_NAMES[day]).join(", ");
}
