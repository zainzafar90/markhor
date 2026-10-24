import type { Interval } from "./report-stats.ts";

function line(cells: string[]): string {
  return `| ${cells.join(" | ")} |`;
}

export function table(header: string[], rows: string[][]): string {
  return [line(header), line(header.map(() => "---")), ...rows.map(line)].join("\n");
}

export function num(value: number | null, digits: number): string {
  return value === null ? "unknown" : value.toFixed(digits);
}

export function usd(value: number | null): string {
  return value === null ? "unknown" : `$${value.toFixed(2)}`;
}

function fixed(value: number): string {
  return Number.isFinite(value) ? value.toFixed(2) : "inf";
}

export function interval(value: Interval | null): string {
  if (value === null) {
    return "n/a";
  }

  return `${fixed(value.estimate)} (${fixed(value.low)}–${fixed(value.high)})`;
}

function pts(share: number): string {
  return `${share >= 0 ? "+" : ""}${(share * 100).toFixed(0)}`;
}

export function points(value: Interval | null): string {
  if (value === null) {
    return "n/a";
  }

  return `${pts(value.estimate)} pts (${pts(value.low)} to ${pts(value.high)})`;
}
