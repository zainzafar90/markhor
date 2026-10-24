import { recordRead } from "./baseline-metrics";
import { parsePage } from "./transcript-contract";

export async function readPage(fixture: string, before: number | null, signal: AbortSignal) {
  const query = new URLSearchParams({ fixture });
  if (before !== null) {
    query.set("before", String(before));
  }
  const started = performance.now();
  const scenario = new URLSearchParams(location.search).get("scenario");
  if (scenario) {
    query.set("scenario", scenario);
  }
  const response = await fetch(`/fixture/page?${query}`, { signal });
  if (!response.ok) {
    throw new Error(`History unavailable (${response.status})`);
  }
  const text = await response.text();
  if (new TextEncoder().encode(text).length > 256 * 1024) {
    throw new Error("Transcript page exceeds payload budget");
  }
  recordRead(fixture, new TextEncoder().encode(text).length, performance.now() - started);
  return parsePage(JSON.parse(text));
}
