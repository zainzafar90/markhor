import type { EnvStatus } from "../environments/environment-status.ts";

const SEPARATOR = /[\\/]/;

function trimSeparators(path: string): string {
  const clean = path.replace(/[\\/]+$/, "");

  return clean === "" ? path.slice(0, 1) : clean;
}

function lastSeparator(path: string): number {
  return Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
}

export function folderName(path: string): string {
  const clean = trimSeparators(path);
  const cut = lastSeparator(clean);

  return cut < 0 || clean.length === 1 ? clean : clean.slice(cut + 1);
}

/* no home is reported, so no ~ */
export function parentPath(path: string): string {
  const clean = trimSeparators(path);
  const cut = lastSeparator(clean);

  if (cut < 0 || clean.length === 1 || !SEPARATOR.test(clean)) {
    return clean;
  }

  return cut === 0 ? clean.slice(0, 1) : clean.slice(0, cut);
}

export function machineState(status: EnvStatus): "Offline" | "Reconnecting" | null {
  switch (status) {
    case "online": {
      return null;
    }
    case "connecting": {
      return "Reconnecting";
    }
    case "offline":
    case "unauthorized": {
      return "Offline";
    }
  }
}
