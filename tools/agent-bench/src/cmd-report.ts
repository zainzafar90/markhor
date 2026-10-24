import { join } from "node:path";

import type { PlanSpec } from "./plan-spec.ts";
import type { PriceTable } from "./prices.ts";
import { buildReport } from "./report-build.ts";
import { renderMarkdown } from "./report-markdown.ts";
import { loadAllRuns, writeAtomic, type BenchPaths } from "./run-store.ts";

function stamp(date: Date): string {
  return date
    .toISOString()
    .replaceAll(":", "-")
    .replace(/\.\d+Z$/, "Z");
}

function pad(value: number): string {
  return String(value).padStart(2, "0");
}

function localDate(date: Date): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/* returns [json path, markdown path] */
export async function reportCommand(
  plan: PlanSpec,
  paths: BenchPaths,
  prices: PriceTable,
  outRoot: string,
): Promise<[string, string]> {
  const report = buildReport(plan, await loadAllRuns(paths), prices);
  const now = new Date();
  const jsonPath = join(outRoot, "tools/agent-bench/results", `${stamp(now)}.json`);
  const markdownPath = join(
    outRoot,
    "docs/perf",
    `${localDate(now)}-orchestration-${plan.name}.md`,
  );

  await writeAtomic(jsonPath, `${JSON.stringify(report, null, 2)}\n`);
  await writeAtomic(markdownPath, renderMarkdown(report));

  return [jsonPath, markdownPath];
}
