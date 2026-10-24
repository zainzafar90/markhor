import { KIB, ms, type Results } from "./bench-gates.ts";
import { max, mean, percentile } from "./bench-stats.ts";

export type Note = { scenario: string; name: string; value: string };

function mib(bytes: number): string {
  return `${(bytes / KIB / KIB).toFixed(1)} MiB`;
}

export function describeRun(results: Results): Note[] {
  const { open, scroll, stream } = results;
  const { a, b } = stream.clients;

  return [
    { scenario: "S1", name: "Cold open (navigation → painted)", value: ms(open.coldOpenMs) },
    { scenario: "S1", name: "Cold switch to the second chat", value: ms(open.coldSwitchMs) },
    {
      scenario: "S1",
      name: "Warm switch p50 / max",
      value: `${ms(percentile(open.warmSwitchMs, 0.5))} / ${ms(max(open.warmSwitchMs))} (${open.warmSwitchMs.length} switches)`,
    },
    {
      scenario: "S2",
      name: "Scroll run",
      value: `${scroll.blocksTraversed} blocks of ${scroll.loadedBlocks} loaded, ${scroll.seconds.toFixed(1)} s, ${Math.round(scroll.pxPerSecond)} px/s, ${scroll.frames} frames`,
    },
    {
      scenario: "S3",
      name: "Event → paint p50 / max, A and B",
      value: `${ms(percentile(a.paintMs, 0.5))} / ${ms(max(a.paintMs))}; ${ms(percentile(b.paintMs, 0.5))} / ${ms(max(b.paintMs))}`,
    },
    {
      scenario: "S3",
      name: "Server RSS mean / samples",
      value: `${(mean(stream.rssKib) / KIB).toFixed(1)} MiB / ${stream.rssKib.length}`,
    },
    {
      scenario: "S3",
      name: "JS heap A, B (after warm-up → end)",
      value: `${mib(a.heapAfterWarmup)} → ${mib(a.heapAtEnd)}; ${mib(b.heapAfterWarmup)} → ${mib(b.heapAtEnd)}`,
    },
    {
      scenario: "S4",
      name: "Switch p95 / reconnect p95 under load",
      value: `${ms(percentile(stream.switching.switchMs, 0.95))} / ${ms(percentile(stream.switching.reconnectMs, 0.95))}`,
    },
    {
      scenario: "S4",
      name: "JS heap A (after warm-up → end)",
      value: `${mib(stream.switching.heapAfterWarmup)} → ${mib(stream.switching.heapAtEnd)}`,
    },
    {
      scenario: "S5",
      name: "Missed events / catch-up time / requests",
      value: `${stream.catchup.missedEvents} / ${ms(stream.catchup.catchUpMs)} / ${stream.catchup.reconnectUrls.map((url) => new URL(url).pathname).join(", ")}`,
    },
  ];
}
