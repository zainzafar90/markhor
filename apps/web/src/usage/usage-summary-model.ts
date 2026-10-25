import type { TokenCounts } from "../contract/usage-contract.ts";
import type { ModelUsageSummary } from "../contract/usage-summary-contract.ts";

export type CountKey = Exclude<keyof TokenCounts, "reported_cost_usd">;

export const COUNT_COLUMNS: readonly { key: CountKey; label: string }[] = [
  { key: "uncached_input_tokens", label: "Input" },
  { key: "cache_read_tokens", label: "Cache read" },
  { key: "cache_write_tokens", label: "Cache write" },
  { key: "output_tokens", label: "Output" },
];

export type Cell = { text: string; exact: string };

export type SummaryLine = Omit<ModelUsageSummary, "model">;

const compact = new Intl.NumberFormat("en-US", {
  notation: "compact",
  maximumSignificantDigits: 3,
});
const whole = new Intl.NumberFormat("en-US");
const dollars = new Intl.NumberFormat("en-US", {
  style: "currency",
  currency: "USD",
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

const NO_USAGE: Cell = { text: "—", exact: "No run reported usage" };

/* runs without usage make every sum a floor */
export function isLowerBound(line: SummaryLine): boolean {
  return line.unknown_runs > 0;
}

export function lowerBoundNote(line: SummaryLine): string {
  const known = line.runs - line.unknown_runs;

  return `${line.unknown_runs} of ${line.runs} runs reported no usage; totals count the other ${known}.`;
}

function bounded(text: string, line: SummaryLine): string {
  return isLowerBound(line) ? `≥${text}` : text;
}

export function tokenCell(line: SummaryLine, key: CountKey): Cell {
  if (line.counts === null) {
    return NO_USAGE;
  }

  const value = line.counts[key];

  if (value === null) {
    return { text: "—", exact: "Unknown: a run didn't report it" };
  }

  const exact = `${whole.format(value)} tokens`;

  return {
    text: bounded(compact.format(value), line),
    exact: isLowerBound(line) ? `At least ${exact}` : exact,
  };
}

export function costCell(line: SummaryLine): Cell {
  if (line.counts === null) {
    return NO_USAGE;
  }

  const cost = line.counts.reported_cost_usd;

  if (cost === null) {
    return { text: "—", exact: "The agent didn't report a cost" };
  }

  const text = dollars.format(cost);

  return {
    text: bounded(text, line),
    exact: isLowerBound(line) ? `At least ${text}, as the agent reported` : "As the agent reported",
  };
}

export function runsCell(line: SummaryLine): Cell {
  return { text: whole.format(line.runs), exact: `${whole.format(line.runs)} runs started` };
}
