import type { TokenCounts } from "../contract/agent/usage-contract.ts";
import type { ModelUsageSummary } from "../contract/agent/usage-summary-contract.ts";

type CountKey = Exclude<keyof TokenCounts, "reported_cost_usd">;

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

export type Completeness = "exact" | "lower-bound" | "maybe-partial";

export const RUN_SUM_NOTE =
  "Sums each run's own tokens. Claude sub-agents still running when a run ends are not counted. Costs are what the agent reported.";

const MAY_EXCLUDE = "may exclude sub-agent tokens";

/* null partial_runs: an older server can't tell */
export function completeness(line: SummaryLine): Completeness {
  if (line.unknown_runs > 0 || (line.partial_runs ?? 0) > 0) {
    return "lower-bound";
  }

  return line.partial_runs === null ? "maybe-partial" : "exact";
}

export function lowerBoundNote(line: SummaryLine): string {
  const known = line.runs - line.unknown_runs;
  const notes: string[] = [];

  if (line.unknown_runs > 0) {
    notes.push(
      `${line.unknown_runs} of ${line.runs} runs reported no usage; totals count the other ${known}.`,
    );
  }

  if (line.partial_runs === null) {
    notes.push(
      "This server doesn't say if runs left out sub-agent tokens; totals may exclude them.",
    );
  } else if (line.partial_runs > 0) {
    notes.push(`${line.partial_runs} of ${line.runs} runs left out sub-agent tokens.`);
  }

  return notes.join(" ");
}

function qualified(exact: string, line: SummaryLine, atLeast: string): string {
  const kind = completeness(line);

  if (kind === "maybe-partial") {
    return `${exact}; ${MAY_EXCLUDE}`;
  }

  return kind === "lower-bound" ? atLeast : exact;
}

function plural(count: number, word: string): string {
  return `${whole.format(count)} ${word}${count === 1 ? "" : "s"}`;
}

export function chatUsageCell(line: SummaryLine): Cell {
  if (line.runs === 0) {
    return { text: "No runs yet", exact: "No run has started in this chat" };
  }

  if (line.counts === null) {
    return { text: `${plural(line.runs, "run")} · usage unknown`, exact: NO_USAGE.exact };
  }

  const input = tokenCell(line, "uncached_input_tokens");
  const output = tokenCell(line, "output_tokens");
  const exact = `Input: ${input.exact}. Output: ${output.exact}.`;

  return {
    text: `${input.text} in · ${output.text} out · ${plural(line.runs, "run")}`,
    exact: completeness(line) === "exact" ? exact : `${exact} ${lowerBoundNote(line)}`,
  };
}

function bounded(text: string, line: SummaryLine): string {
  return completeness(line) === "exact" ? text : `≥${text}`;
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
    exact: qualified(exact, line, `At least ${exact}`),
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
    exact: qualified("As the agent reported", line, `At least ${text}, as the agent reported`),
  };
}

export function runsCell(line: SummaryLine): Cell {
  return { text: whole.format(line.runs), exact: `${whole.format(line.runs)} runs started` };
}
