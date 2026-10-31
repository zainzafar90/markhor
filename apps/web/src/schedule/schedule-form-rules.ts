import {
  MAX_EVERY_MINUTES,
  MIN_EVERY_MINUTES,
} from "../contract/schedule/schedule-plan-contract.ts";
import type { EveryUnit } from "./schedule-form.ts";

export const NAME_MAX = 80;
export const PROMPT_MAX = 20_000;

const TIME_PATTERN = /^([01]\d|2[0-3]):[0-5]\d$/;
const ONCE_PATTERN = /^(\d{4})-(\d{2})-(\d{2})T([01]\d|2[0-3]):[0-5]\d$/;

/* people count characters they see, not UTF-16 units */
function length(text: string): number {
  return [...text].length;
}

export function nameProblem(name: string): string | null {
  const size = length(name.trim());

  if (size === 0) {
    return "Give the task a name.";
  }

  return size > NAME_MAX ? `Use ${NAME_MAX} characters or fewer.` : null;
}

export function promptProblem(prompt: string): string | null {
  const size = length(prompt.trim());

  if (size === 0) {
    return "Write the prompt to send.";
  }

  return size > PROMPT_MAX ? `Use ${PROMPT_MAX} characters or fewer.` : null;
}

export function timeProblem(time: string): string | null {
  return TIME_PATTERN.test(time) ? null : "Pick a time of day.";
}

export function onceProblem(at: string): string | null {
  const found = ONCE_PATTERN.exec(at);

  if (!found) {
    return "Pick a date and time.";
  }

  const [year, month, day] = [Number(found[1]), Number(found[2]), Number(found[3])];
  const date = new Date(Date.UTC(year, month - 1, day));
  const real =
    date.getUTCFullYear() === year && date.getUTCMonth() === month - 1 && date.getUTCDate() === day;

  return real ? null : "That date does not exist.";
}

export function zoneProblem(timeZone: string): string | null {
  try {
    new Intl.DateTimeFormat("en", { timeZone }).resolvedOptions();
    return timeZone === "" ? "Pick a time zone." : null;
  } catch (error) {
    if (error instanceof RangeError) {
      return "That time zone is not known.";
    }

    throw error;
  }
}

export type EveryMinutes = { ok: true; minutes: number } | { ok: false; problem: string };

export function everyMinutes(amount: string, unit: EveryUnit): EveryMinutes {
  const count = Number(amount.trim());
  const minutes = unit === "hours" ? count * 60 : count;
  const range = `Choose from ${MIN_EVERY_MINUTES} minutes to ${MAX_EVERY_MINUTES / 60} hours.`;

  if (amount.trim() === "" || !Number.isInteger(count)) {
    return { ok: false, problem: "Use a whole number." };
  }

  if (minutes < MIN_EVERY_MINUTES || minutes > MAX_EVERY_MINUTES) {
    return { ok: false, problem: range };
  }

  return { ok: true, minutes };
}
