import {
  atMost,
  KIB,
  MIB,
  noLongTasks,
  rssGate,
  timing,
  within,
  type Gate,
} from "./bench-gate-builders.ts";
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

function openGates(open: OpenResult): Gate[] {
  const p95 = percentile(open.warmSwitchMs, 0.95);
  const kib = open.firstPageBytes / KIB;

  return [
    timing("S1", "Warm switch p95", p95, 20),
    {
      scenario: "S1",
      name: "First page blocks",
      target: "≤ 100",
      measured: String(open.firstPageBlocks),
      value: open.firstPageBlocks,
      kind: "server-equal",
      pass: atMost(open.firstPageBlocks, 100),
    },
    {
      scenario: "S1",
      name: "First page size",
      target: "≤ 256 KiB",
      measured: `${kib.toFixed(1)} KiB`,
      value: kib,
      kind: "server-equal",
      pass: atMost(kib, 256),
      limit: 256,
    },
  ];
}

/* the S2 and S13 scroll floor */
export function fpsGate(scenario: string, name: string, fps: number): Gate {
  return {
    scenario,
    name,
    target: "≥ 55",
    measured: fps.toFixed(1),
    value: fps,
    kind: "plain",
    pass: Number.isFinite(fps) && fps >= 55,
  };
}

function scrollGates(scroll: ScrollResult): Gate[] {
  return [
    fpsGate("S2", "Scroll FPS, average", scroll.fps),
    noLongTasks("S2", "Long tasks > 50 ms, steady state", scroll.longTasks),
  ];
}

function streamGates(stream: StreamResult): Gate[] {
  const { a, b } = stream.clients;

  return [
    within("S3", "Event → paint p95, client A", a.paintMs, 50),
    within("S3", "Event → paint p95, client B", b.paintMs, 50),
    rssGate("S3", "Server RSS, max", max(stream.rssKib)),
    ...heapGates("S3", "Client A", a.heapAfterWarmup, a.heapAtEnd),
    ...heapGates("S3", "Client B", b.heapAfterWarmup, b.heapAtEnd),
  ];
}

/* parse cache may fill; beyond is retention */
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
      value: afterMib - beforeMib,
      kind: "heap",
      pass: atMost(afterMib - beforeMib, allowanceMib),
      limit: allowanceMib,
    },
    {
      scenario,
      name: `${who} heap`,
      target: `≤ ${CLIENT_BUDGET_MIB} MiB`,
      measured: `${afterMib.toFixed(1)} MiB`,
      value: afterMib,
      kind: "heap",
      pass: atMost(afterMib, CLIENT_BUDGET_MIB),
      limit: CLIENT_BUDGET_MIB,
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
    value: switching.cyclesDone,
    kind: "plain",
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
    value: catchup.reconnectBytes / KIB,
    kind: "plain",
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
