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

function absoluteParent(path: string): string {
  const clean = trimSeparators(path);
  const cut = lastSeparator(clean);

  if (cut < 0 || clean.length === 1 || !SEPARATOR.test(clean)) {
    return clean;
  }

  return cut === 0 ? clean.slice(0, 1) : clean.slice(0, cut);
}

/* ~ only when home sits above folder */
export function parentPath(path: string, home?: string): string {
  const parent = absoluteParent(path);
  const root = home === undefined || home === "" ? "" : trimSeparators(home);

  if (root === "" || !parent.startsWith(root)) {
    return parent;
  }

  const rest = parent.slice(root.length);

  if (rest === "" || SEPARATOR.test(rest[0] ?? "")) {
    return `~${rest}`;
  }

  return parent;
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

/* loading counts: row must not pop in */
export function showsBranchRow(state: {
  branch: string | null;
  inProject: boolean;
  detached: boolean;
  loading: boolean;
}): boolean {
  return state.branch !== null || state.inProject || state.detached || state.loading;
}
