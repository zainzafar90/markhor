import { execFile } from "node:child_process";
import { cpus, platform, release, totalmem } from "node:os";
import { promisify } from "node:util";

const run = promisify(execFile);

export type MachineInfo = {
  chip: string;
  ramGiB: number;
  os: string;
  chromium: string;
  node: string;
  commit: string;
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

export async function machineInfo(chromium: string, root: string): Promise<MachineInfo> {
  const os =
    platform() === "darwin"
      ? `macOS ${await read("sw_vers", ["-productVersion"], "unknown")} (Darwin ${release()})`
      : `${platform()} ${release()}`;
  const chip =
    platform() === "darwin"
      ? await read("sysctl", ["-n", "machdep.cpu.brand_string"], "unknown")
      : (cpus()[0]?.model ?? "unknown");

  const dirty = (await read("git", ["-C", root, "status", "--porcelain"], "")) !== "";

  return {
    chip: `${chip}, ${cpus().length} cores`,
    ramGiB: Math.round(totalmem() / 1024 ** 3),
    os,
    chromium,
    node: process.version,
    commit: `${await read("git", ["-C", root, "rev-parse", "--short", "HEAD"], "unknown")}${dirty ? "+dirty" : ""}`,
  };
}
