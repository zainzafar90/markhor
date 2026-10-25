import { max, percentile } from "./bench-stats.ts";
import type { ColdOpenResult } from "./scenario-cold-open.ts";
import type { FindResult } from "./scenario-find.ts";
import type { FindStreamResult } from "./scenario-find-stream.ts";
import type { FollowResult } from "./scenario-follow.ts";
import type { OpenResult } from "./scenario-open.ts";
import type { PreloadResult } from "./scenario-preload.ts";
import type { ProbeCheckResult } from "./scenario-probe-check.ts";
import type { ReflowFollowResult } from "./scenario-reflow-follow.ts";
import type { ResizeSweepResult } from "./scenario-resize-sweep.ts";
import type { ScrollResult } from "./scenario-scroll.ts";
import type { SendFollowResult } from "./scenario-send-follow.ts";
import type { StreamResult } from "./scenario-stream.ts";
import type { StripResult } from "./scenario-strip.ts";

export type Gate = {
  scenario: string;
  name: string;
  target: string;
  measured: string;
  pass: boolean;
};

export type Results = {
  open: OpenResult;
  scroll: ScrollResult;
  stream: StreamResult;
  cold: ColdOpenResult;
  preload: PreloadResult;
  follow: FollowResult;
  sendFollow: SendFollowResult;
  probeCheck: ProbeCheckResult;
  reflowFollow: ReflowFollowResult;
  resizeSweep: ResizeSweepResult;
  find: FindResult;
  findScroll: ScrollResult;
  strip: StripResult;
  findStream: FindStreamResult;
};

export const KIB = 1024;
const MIB = 1024 * KIB;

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
    ...heapGates("S3", "Client A", a.heapAfterWarmup, a.heapAtEnd),
    ...heapGates("S3", "Client B", b.heapAfterWarmup, b.heapAtEnd),
  ];
}

/* the parse cache may fill; anything beyond is retention */
const CACHE_CAP_MIB = 16;
const CLIENT_BUDGET_MIB = 250;

function heapGates(scenario: string, who: string, before: number, after: number): Gate[] {
  const beforeMib = before / MIB;
  const afterMib = after / MIB;
  const allowanceMib = CACHE_CAP_MIB + 0.15 * beforeMib;

  return [
    {
      scenario,
      name: `${who} heap growth`,
      target: `≤ +${allowanceMib.toFixed(1)} MiB (16 MiB cache cap + 15%)`,
      measured: `${beforeMib.toFixed(1)} → ${afterMib.toFixed(1)} MiB (+${(afterMib - beforeMib).toFixed(1)})`,
      pass: atMost(afterMib - beforeMib, allowanceMib),
    },
    {
      scenario,
      name: `${who} heap`,
      target: `≤ ${CLIENT_BUDGET_MIB} MiB`,
      measured: `${afterMib.toFixed(1)} MiB`,
      pass: atMost(afterMib, CLIENT_BUDGET_MIB),
    },
  ];
}

function cycleGates(stream: StreamResult): Gate[] {
  const { switching, catchup } = stream;
  const allowance = 2 * catchup.missedBytes + 16 * KIB;
  const ratio = catchup.reconnectBytes / catchup.missedBytes;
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
    measured:
      catchup.reconnectBytes === 0
        ? "not measured: no reconnect bytes counted"
        : `${(catchup.reconnectBytes / KIB).toFixed(1)} KiB for ${(catchup.missedBytes / KIB).toFixed(1)} KiB missed (${ratio.toFixed(2)}×)`,
    pass: catchup.reconnectBytes > 0 && atMost(catchup.reconnectBytes, allowance),
  };

  const growth = heapGates(
    "S4",
    `After ${switching.warmupCycles} warm-up cycles`,
    switching.heapAfterWarmup,
    switching.heapAtEnd,
  );

  return [...growth, cycles, bytes];
}

export function evaluateGates(results: Results): Gate[] {
  return [
    ...openGates(results.open),
    ...scrollGates(results.scroll),
    ...streamGates(results.stream),
    ...cycleGates(results.stream),
  ];
}
