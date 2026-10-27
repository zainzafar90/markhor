import { execFile } from "node:child_process";
import { cpus, platform, release, totalmem } from "node:os";
import { promisify } from "node:util";

import { readLoad, type LoadReading } from "./bench-load.ts";

const run = promisify(execFile);

export type MachineInfo = {
  chip: string;
  ramGiB: number;
  os: string;
  /* null when that engine was not run */
  chromium: string | null;
  webkit: string | null;
  node: string;
  commit: string;
  load: LoadReading;
};

async function read(command: string, args: string[], fallback: string): Promise<string> {
  try {
    const { stdout } = await run(command, args, { timeout: 5_000 });

    return stdout.trim();
  } catch (error) {
    console.error(`bench: ${command} ${args.join(" ")} failed`, error);

    return fallback;
  }
}

export type EngineVersions = { chromium: string | null; webkit: string | null };

export async function machineInfo(
  { chromium, webkit }: EngineVersions,
  root: string,
): Promise<MachineInfo> {
  const os =
    platform() === "darwin"
      ? `macOS ${await read("sw_vers", ["-productVersion"], "unknown")} (Darwin ${release()})`
      : `${platform()} ${release()}`;
  const chip =
    platform() === "darwin"
      ? await read("sysctl", ["-n", "machdep.cpu.brand_string"], "unknown")
      : (cpus()[0]?.model ?? "unknown");

  const load = readLoad();

  if (load.noisy) {
    console.error(
      `bench: load average ${load.oneMinute.toFixed(2)} on ${load.cores} cores; the run is flagged noisy`,
    );
  }

  const dirty = (await read("git", ["-C", root, "status", "--porcelain"], "")) !== "";

  return {
    chip: `${chip}, ${cpus().length} cores`,
    ramGiB: Math.round(totalmem() / 1024 ** 3),
    os,
    chromium,
    webkit,
    node: process.version,
    load,
    commit: `${await read("git", ["-C", root, "rev-parse", "--short", "HEAD"], "unknown")}${dirty ? "+dirty" : ""}`,
  };
}
