import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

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

/* docs/perf markdown, plus results JSON when given */
export async function writeRunFiles(
  root: string,
  startedAt: Date,
  name: string,
  markdown: string,
  json: object | null,
): Promise<string[]> {
  const perfDir = join(root, "docs/perf");
  const markdownPath = join(perfDir, `${localDate(startedAt)}-${name}.md`);

  await mkdir(perfDir, { recursive: true });
  await writeFile(markdownPath, markdown);

  if (json === null) {
    return [markdownPath];
  }

  const resultsDir = join(root, "tools/bench/results");
  const jsonPath = join(resultsDir, `${stamp(startedAt)}-${name}.json`);

  await mkdir(resultsDir, { recursive: true });
  await writeFile(jsonPath, `${JSON.stringify(json, null, 2)}\n`);

  return [jsonPath, markdownPath];
}
