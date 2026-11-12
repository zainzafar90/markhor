import { dirname } from "node:path";
import { webkit, type Browser } from "playwright";

import { footprintBytes, newPid, pidsMatching, webContentPids } from "./bench-engine-memory.ts";
import { webkitHelperCommand } from "./bench-webkit-process.ts";

/* the page's process, plus the GPU-side ones */
export type ClientProcs = { page: number; gpu: number[] };

type CdpProcess = { type: string; id: number };

export function splitProcesses(infos: readonly CdpProcess[]): {
  renderers: number[];
  gpu: number[];
} {
  const ids = (type: string): number[] =>
    infos.filter((info) => info.type === type).map((info) => info.id);

  return { renderers: ids("renderer"), gpu: ids("GPU") };
}

/* spare renderers idle small, so the biggest is the page's */
export async function biggestFootprint(pids: readonly number[]): Promise<number> {
  const sized = await Promise.all(
    pids.map(async (pid) => ({ pid, bytes: await footprintBytes(pid) })),
  );
  const [best] = sized.toSorted((left, right) => right.bytes - left.bytes);

  if (best === undefined) {
    throw new Error("Chromium reported no renderer process");
  }

  return best.pid;
}

export async function chromiumProcs(browser: Browser): Promise<ClientProcs> {
  const cdp = await browser.newBrowserCDPSession();

  try {
    const { processInfo } = await cdp.send("SystemInfo.getProcessInfo");
    const { renderers, gpu } = splitProcesses(processInfo);

    return { page: await biggestFootprint(renderers), gpu };
  } finally {
    await cdp.detach();
  }
}

/* page pid from the open-time diff; helpers found now */
export async function webkitProcs(before: ReadonlySet<number>): Promise<ClientProcs> {
  const home = dirname(webkit.executablePath());
  const page = newPid(before, await webContentPids());
  const gpu = await pidsMatching((line) => webkitHelperCommand(line, home));

  return { page, gpu: [...gpu] };
}
