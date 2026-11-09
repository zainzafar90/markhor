export type IdleChoice = { value: string; label: string };

const PRESETS = [1, 4, 12, 24, 72, 168];

function hoursLabel(hours: number): string {
  if (hours % 24 === 0) {
    const days = hours / 24;

    return days === 1 ? "1 day" : `${days} days`;
  }

  return hours === 1 ? "1 hour" : `${hours} hours`;
}

/* a saved value off the presets still shows */
export function idleChoices(current: number): IdleChoice[] {
  const hours = PRESETS.includes(current)
    ? PRESETS
    : [...PRESETS, current].toSorted((a, b) => a - b);

  return hours.map((each) => ({ value: String(each), label: hoursLabel(each) }));
}

export function asIdleHours(value: string): number | null {
  const hours = Number(value);

  return Number.isInteger(hours) && hours > 0 ? hours : null;
}
