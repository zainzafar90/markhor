import { basename } from "node:path";

export function webContentCommand(line: string, home: string): boolean {
  const executable = line.trim().split(/\s+/)[1] ?? "";

  if (!executable.startsWith(`${home}/`)) {
    return false;
  }

  return (
    executable.startsWith(`${home}/com.apple.WebKit.WebContent.xpc/`) ||
    ["WPEWebProcess", "WebKitWebProcess"].includes(basename(executable))
  );
}

/* macOS GPU and network helpers, not the content process */
export function webkitHelperCommand(line: string, home: string): boolean {
  const executable = line.trim().split(/\s+/)[1] ?? "";

  return ["com.apple.WebKit.GPU.xpc", "com.apple.WebKit.Networking.xpc"].some((name) =>
    executable.startsWith(`${home}/${name}/`),
  );
}

export function linuxFootprint(rollup: string): number {
  const resident = /^Pss:\s+(\d+) kB$/m.exec(rollup)?.[1];
  const swapped = /^SwapPss:\s+(\d+) kB$/m.exec(rollup)?.[1];

  if (resident === undefined || swapped === undefined) {
    throw new Error("WebKit smaps_rollup has no Pss or SwapPss");
  }

  const bytes = (Number(resident) + Number(swapped)) * 1024;

  if (!Number.isFinite(bytes) || bytes <= 0) {
    throw new Error("WebKit footprint must be positive");
  }

  return bytes;
}
