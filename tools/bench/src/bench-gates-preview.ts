import { KIB, atMost, mib, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { PreviewHost } from "./scenario-preview-host.ts";
import type { PreviewLoad } from "./scenario-preview-load.ts";

const SIGN_IN_MS = 250;
/* spec scan budget plus sign-in budget */
const OPEN_MS = 400;
const OVERHEAD_MS = 5;
const ASSET_GROWTH = 1.1;
const SCAN_MS = 150;
const SCAN_CPU_MS = 30;
const IDLE_CPU_MS = 25;
const BASE_MIB = 4;
const PER_CONNECTION_KIB = 64;

export type PreviewMeasured = { load: PreviewLoad; host: PreviewHost };

export function overheadMs(direct: readonly number[], through: readonly number[]): number {
  return percentile(through, 0.95) - percentile(direct, 0.95);
}

function overheadGate(name: string, direct: readonly number[], through: readonly number[]): Gate {
  const extra = overheadMs(direct, through);

  return once(
    "S40",
    name,
    `p95 ≤ +${OVERHEAD_MS} ms`,
    `${extra >= 0 ? "+" : ""}${ms(extra)} (${through.length} samples)`,
    extra,
    atMost(extra, OVERHEAD_MS),
  );
}

/* per round, the gateway's time over the direct time; the median ignores a noisy round */
export function assetRatio(direct: readonly number[], through: readonly number[]): number {
  const ratios = direct.map((plain, round) => (through[round] ?? Number.NaN) / plain);

  return percentile(ratios, 0.5);
}

function assetGate(assets: PreviewLoad["assets"]): Gate {
  const ratio = assetRatio(assets.directMs, assets.gatewayMs);

  return once(
    "S40",
    "200 small assets, load time through the gateway",
    "median round ≤ +10%",
    `${((ratio - 1) * 100).toFixed(1)}% (${percentile(assets.directMs, 0.5).toFixed(1)} ms direct, ${percentile(assets.gatewayMs, 0.5).toFixed(1)} ms through, ${assets.directMs.length} rounds)`,
    ratio,
    atMost(ratio, ASSET_GROWTH),
  );
}

function scanGates(scan: PreviewHost["scan"]): Gate[] {
  const cpu = scan.cpuMsEach + scan.toolCpuMsEach;

  return [
    onceWithin(
      "S40",
      `One scan with ${scan.processes} extra processes, wall time`,
      scan.wallMs,
      SCAN_MS,
      "scans",
    ),
    once(
      "S40",
      "One scan, cpu (server plus netstat)",
      `≤ ${SCAN_CPU_MS} ms`,
      `${cpu.toFixed(0)} ms (${scan.cpuMsEach.toFixed(0)} server, ${scan.toolCpuMsEach.toFixed(0)} tools)`,
      cpu,
      atMost(cpu, SCAN_CPU_MS),
    ),
  ];
}

function idleGate(idle: PreviewHost["idle"]): Gate {
  const quiet = idle.sockets === 1 && idle.children === 0;

  return once(
    "S40",
    "No pane open: one listening socket, no child process, idle cpu",
    `1 socket, 0 children, ≤ ${IDLE_CPU_MS} ms cpu`,
    `${idle.sockets} sockets, ${idle.children} children, ${idle.cpuMs.toFixed(0)} ms in ${idle.seconds} s`,
    idle.cpuMs,
    quiet && atMost(idle.cpuMs, IDLE_CPU_MS),
  );
}

function memoryGate(memory: PreviewHost["memory"]): Gate {
  const limitKib = BASE_MIB * KIB + memory.connections * PER_CONNECTION_KIB;

  return once(
    "S40",
    "Gateway memory, ten slots with idle connections",
    `≤ ${BASE_MIB} MiB + ${PER_CONNECTION_KIB} KiB per connection`,
    `${mib(memory.growthKib * KIB)} for ${memory.connections} connections (limit ${mib(limitKib * KIB)})`,
    memory.growthKib,
    atMost(memory.growthKib, limitKib),
  );
}

export function previewGates({ load, host }: PreviewMeasured): Gate[] {
  return [
    onceWithin(
      "S40",
      "Pane open to first upstream byte: ticket and redirect",
      load.signInMs,
      SIGN_IN_MS,
      "sign-ins",
    ),
    onceWithin("S40", "Pane open with a fresh scan", load.openMs, OPEN_MS, "opens"),
    overheadGate("Gateway overhead per request", load.direct, load.viaGateway),
    assetGate(load.assets),
    overheadGate("HMR message through the tunnel", load.echo.directMs, load.echo.gatewayMs),
    ...scanGates(host.scan),
    idleGate(host.idle),
    memoryGate(host.memory),
  ];
}

export function previewNotes({ load }: PreviewMeasured): Note[] {
  return [
    {
      scenario: "S40",
      name: "Method",
      value:
        "loopback, a Node dev server marked for the chat; sign-in is ticket, enter redirect and first byte; the tunnel echoes raw bytes after the 101 with no frame parsing",
    },
    {
      scenario: "S40",
      name: "Sign-in p50 / p95",
      value: `${ms(percentile(load.signInMs, 0.5))} / ${ms(percentile(load.signInMs, 0.95))}`,
    },
    {
      scenario: "S40",
      name: "Not measured here",
      value:
        "a browser rendering the frame, Vite HMR end to end, the tailnet legs, Linux /proc scans, and the netstat cpu counted only on macOS (timed by re-running the same command)",
    },
  ];
}
