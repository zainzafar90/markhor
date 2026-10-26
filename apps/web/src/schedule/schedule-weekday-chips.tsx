import type { ReactElement } from "react";

import { toggleWeekday, WEEKDAY_NAMES, WEEKDAY_ORDER } from "./schedule-weekdays.ts";

export function ScheduleWeekdayChips(props: {
  days: readonly number[];
  onChange(days: number[]): void;
}): ReactElement {
  return (
    <div className="schedule-days" role="group" aria-label="Days of the week">
      {WEEKDAY_ORDER.map((day) => (
        <button
          key={day}
          type="button"
          className="schedule-day"
          aria-pressed={props.days.includes(day)}
          onClick={() => props.onChange(toggleWeekday(props.days, day))}
        >
          {WEEKDAY_NAMES[day]}
        </button>
      ))}
    </div>
  );
}
