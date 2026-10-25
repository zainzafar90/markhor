import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { footprintBytes, pidsMatching } from "./bench-engine-memory.ts";
import { MIB } from "./bench-gate-builders.ts";

const run = promisify(execFile);

/* every WebKit helper: content, network, GPU */
export function webkitPids(): Promise<Set<number>> {
  return pidsMatching((line) => line.includes("com.apple.WebKit"));
}

async function alive(pids: readonly number[]): Promise<number[]> {
  const checks = await Promise.all(
    pids.map((pid) =>
      run("kill", ["-0", String(pid)]).then(
        () => pid,
        () => null,
      ),
    ),
  );

  return checks.filter((pid) => pid !== null);
}

export type Footprint = { mib: number; processes: number };

export async function footprintMiB(pids: readonly number[]): Promise<Footprint> {
  const live = await alive(pids);
  const bytes = await Promise.all(live.map(footprintBytes));

  return { mib: bytes.reduce((sum, value) => sum + value, 0) / MIB, processes: live.length };
}

function cpuSeconds(text: string): number {
  return text
    .trim()
    .split(":")
    .map(Number)
    .reduce((total, part) => total * 60 + part, 0);
}

/* CPU seconds used so far, per live pid */
export async function cpuTimes(pids: readonly number[]): Promise<Map<number, number>> {
  const live = await alive(pids);
  const { stdout } = await run("ps", ["-o", "pid=,time=", "-p", live.join(",")]);
  const times = new Map<number, number>();

  for (const line of stdout.split("\n").filter(Boolean)) {
    const [pid = "", time = ""] = line.trim().split(/\s+/);

    times.set(Number(pid), cpuSeconds(time));
  }

  return times;
}

/* an exited pid adds nothing after start */
export function cpuPercent(
  start: ReadonlyMap<number, number>,
  end: ReadonlyMap<number, number>,
  seconds: number,
): number {
  let used = 0;

  for (const [pid, before] of start) {
    used += (end.get(pid) ?? before) - before;
  }

  return (used / seconds) * 100;
}
