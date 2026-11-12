import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { dirname } from "node:path";
import { promisify } from "node:util";
import { webkit, type BrowserContext, type Page } from "playwright";

import { createByteLog, type ByteMeter } from "./bench-byte-meter.ts";
import { linuxFootprint, webContentCommand } from "./bench-webkit-process.ts";

const run = promisify(execFile);
const TOOL_TIMEOUT_MS = 10_000;
const FOOTPRINT = /Footprint:\s+(\d+) B/;

/* JS heap on Chromium, WebContent footprint on WebKit */
export type MemoryProbe = { kind: "js-heap" | "footprint"; bytes(): Promise<number> };

type ChromeProbes = { memory: MemoryProbe; cdpMeter: ByteMeter };

function metric(metrics: { name: string; value: number }[], name: string): number {
  const found = metrics.find((entry) => entry.name === name);

  if (!found) {
    throw new Error(`CDP Performance.getMetrics has no ${name}`);
  }

  return found.value;
}

/* body bytes cross-check the proxy */
export async function chromeProbes(context: BrowserContext, page: Page): Promise<ChromeProbes> {
  const cdp = await context.newCDPSession(page);
  const urls = new Map<string, string>();
  const cdpMeter = createByteLog();

  cdp.on("Network.requestWillBeSent", (event) => urls.set(event.requestId, event.request.url));
  cdp.on("Network.dataReceived", (event) => {
    cdpMeter.note(event.dataLength, urls.get(event.requestId) ?? "");
  });
  await cdp.send("Network.enable");
  await cdp.send("Performance.enable");

  const bytes = async (): Promise<number> => {
    await cdp.send("HeapProfiler.collectGarbage");

    const { metrics } = await cdp.send("Performance.getMetrics");

    return metric(metrics, "JSHeapUsedSize");
  };

  return { memory: { kind: "js-heap", bytes }, cdpMeter };
}

/* pids whose ps command line passes the test */
export async function pidsMatching(test: (command: string) => boolean): Promise<Set<number>> {
  const { stdout } = await run("ps", ["-axo", "pid=,command="], { timeout: TOOL_TIMEOUT_MS });
  const pids = stdout
    .split("\n")
    .filter(test)
    .map((line) => Number.parseInt(line.trim(), 10));

  return new Set(pids.filter(Number.isInteger));
}

/* Playwright's own WebKit, not Safari's */
export function webContentPids(): Promise<Set<number>> {
  const home = dirname(webkit.executablePath());

  return pidsMatching((line) => webContentCommand(line, home));
}

export function newPid(before: ReadonlySet<number>, after: ReadonlySet<number>): number {
  const fresh = [...after].filter((pid) => !before.has(pid));
  const [pid] = fresh;

  if (fresh.length !== 1 || pid === undefined) {
    throw new Error(`expected 1 new WebContent process, found ${fresh.length}`);
  }

  return pid;
}

const GRAPHICS =
  /^\s*(\d+) B\s+\d+ B\s+\d+ B\s+\d+\s+Owned physical footprint \(unmapped\) \(graphics\)/m;

/* graphics: dirty compositor buffers, 0 when no row */
export type FootprintParts = { total: number; graphics: number };

export function parseFootprint(stdout: string): FootprintParts | null {
  const total = FOOTPRINT.exec(stdout)?.[1];

  if (total === undefined) {
    return null;
  }

  return { total: Number(total), graphics: Number(GRAPHICS.exec(stdout)?.[1] ?? 0) };
}

/* macOS only: Linux has no graphics split */
export async function footprintParts(pid: number): Promise<FootprintParts> {
  const { stdout } = await run("footprint", ["-p", String(pid), "-f", "bytes"], {
    timeout: TOOL_TIMEOUT_MS,
  });
  const parts = parseFootprint(stdout);

  if (parts === null) {
    throw new Error(`footprint printed no Footprint line for pid ${pid}`);
  }

  return parts;
}

export async function footprintBytes(pid: number): Promise<number> {
  if (process.platform === "linux") {
    return linuxFootprint(await readFile(`/proc/${pid}/smaps_rollup`, "utf8"));
  }

  return (await footprintParts(pid)).total;
}

export function webkitMemory(pid: number): MemoryProbe {
  return { kind: "footprint", bytes: () => footprintBytes(pid) };
}
