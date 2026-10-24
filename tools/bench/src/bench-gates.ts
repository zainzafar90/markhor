import { max, percentile } from "./bench-stats.ts";
import type { OpenResult } from "./scenario-open.ts";
import type { ScrollResult } from "./scenario-scroll.ts";
import type { StreamResult } from "./scenario-stream.ts";

export type Gate = {
  scenario: string;
  name: string;
  target: string;
  measured: string;
  pass: boolean;
};

export type Results = { open: OpenResult; scroll: ScrollResult; stream: StreamResult };

export const KIB = 1024;

export function ms(value: number): string {
  return `${value.toFixed(1)} ms`;
}

function atMost(value: number, limit: number): boolean {
  return Number.isFinite(value) && value <= limit;
}

function openGates(open: OpenResult): Gate[] {
  const p95 = percentile(open.warmSwitchMs, 0.95);
  const kib = open.firstPageBytes / KIB;

  return [
    {
      scenario: "S1",
      name: "Warm switch p95",
      target: "≤ 100 ms",
      measured: ms(p95),
      pass: atMost(p95, 100),
    },
    {
      scenario: "S1",
      name: "First page blocks",
      target: "≤ 100",
      measured: String(open.firstPageBlocks),
      pass: atMost(open.firstPageBlocks, 100),
    },
    {
      scenario: "S1",
      name: "First page size",
      target: "≤ 256 KiB",
      measured: `${kib.toFixed(1)} KiB`,
      pass: atMost(kib, 256),
    },
  ];
}

function scrollGates(scroll: ScrollResult): Gate[] {
  const longest = max(scroll.longTasks.map((task) => task.duration));
  const count = scroll.longTasks.length;

  return [
    {
      scenario: "S2",
      name: "Scroll FPS, average",
      target: "≥ 55",
      measured: scroll.fps.toFixed(1),
      pass: Number.isFinite(scroll.fps) && scroll.fps >= 55,
    },
    {
      scenario: "S2",
      name: "Long tasks > 50 ms, steady state",
      target: "none",
      measured: count === 0 ? "none" : `${count}, longest ${ms(longest)}`,
      pass: count === 0,
    },
  ];
}

function streamGates(stream: StreamResult): Gate[] {
  const { a, b } = stream.clients;
  const rssMib = max(stream.rssKib) / KIB;
  const paint = (name: string, samples: number[]): Gate => {
    const p95 = percentile(samples, 0.95);

    return {
      scenario: "S3",
      name: `Event → paint p95, client ${name}`,
      target: "≤ 50 ms",
      measured: `${ms(p95)} (${samples.length} samples)`,
      pass: atMost(p95, 50),
    };
  };
  const growth = (scenario: string, name: string, percent: number): Gate => ({
    scenario,
    name,
    target: "≤ 15%",
    measured: `${percent.toFixed(1)}%`,
    pass: atMost(percent, 15),
  });

  return [
    paint("A", a.paintMs),
    paint("B", b.paintMs),
    {
      scenario: "S3",
      name: "Server RSS, max",
      target: "≤ 250 MiB",
      measured: `${rssMib.toFixed(1)} MiB`,
      pass: atMost(rssMib, 250),
    },
    growth("S3", "Client A memory growth", a.growthPercent),
    growth("S3", "Client B memory growth", b.growthPercent),
  ];
}

function cycleGates(stream: StreamResult): Gate[] {
  const { switching, catchup } = stream;
  const allowance = 2 * catchup.missedBytes + 16 * KIB;
  const ratio = catchup.reconnectBytes / catchup.missedBytes;
  const growth: Gate = {
    scenario: "S4",
    name: `Memory growth after ${switching.warmupCycles} warm-up cycles`,
    target: "≤ 15%",
    measured: `${switching.growthPercent.toFixed(1)}%`,
    pass: atMost(switching.growthPercent, 15),
  };
  const cycles: Gate = {
    scenario: "S4",
    name: "Switch and reconnect cycles done during S3",
    target: String(switching.cyclesPlanned),
    measured: String(switching.cyclesDone),
    pass: switching.cyclesDone === switching.cyclesPlanned,
  };
  const bytes: Gate = {
    scenario: "S5",
    name: `Bytes on reconnect after ${catchup.offlineSeconds} s offline`,
    target: "≤ 2 × missed event bytes + 16 KiB",
    measured: `${(catchup.reconnectBytes / KIB).toFixed(1)} KiB for ${(catchup.missedBytes / KIB).toFixed(1)} KiB missed (${ratio.toFixed(2)}×)`,
    pass: atMost(catchup.reconnectBytes, allowance),
  };

  return [growth, cycles, bytes];
}

export function evaluateGates(results: Results): Gate[] {
  return [
    ...openGates(results.open),
    ...scrollGates(results.scroll),
    ...streamGates(results.stream),
    ...cycleGates(results.stream),
  ];
}
