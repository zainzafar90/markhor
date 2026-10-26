import { readFile } from "node:fs/promises";

import { cpuMs } from "./bench-search-calls.ts";
import { procCpuMs } from "./bench-terminal-events.ts";

/* Linux clock ticks a second; the usual value */
const TICKS_PER_SECOND = 100;

/* cpu the server process has used; /proc ticks beat ps's whole seconds on Linux */
export async function serverCpuMs(pid: number): Promise<number> {
  if (process.platform === "linux") {
    return procCpuMs(await readFile(`/proc/${pid}/stat`, "utf8"), TICKS_PER_SECOND);
  }

  return cpuMs(pid);
}
