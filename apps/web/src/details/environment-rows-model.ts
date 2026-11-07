import type { EnvStatus } from "../environments/environment-status.ts";

const HOME_PATTERN = /^(\/Users\/[^/]+|\/home\/[^/]+|\/root)(?=\/|$)/;

/* home is guessed from the path */
export function inferHome(path: string): string | null {
  return HOME_PATTERN.exec(path)?.[1] ?? null;
}

function trimSlash(path: string): string {
  return path.length > 1 ? path.replace(/\/+$/, "") : path;
}

export function folderName(path: string): string {
  const clean = trimSlash(path);

  return clean === "/" ? "/" : clean.slice(clean.lastIndexOf("/") + 1);
}

/* /Users/z/projects/fun/markhor -> ~/projects/fun */
export function shortParent(path: string, home: string | null): string {
  const clean = trimSlash(path);

  if (!clean.startsWith("/") || clean === "/") {
    return "";
  }

  const cut = clean.lastIndexOf("/");
  const parent = cut === 0 ? "/" : clean.slice(0, cut);

  if (home === null) {
    return parent;
  }

  if (parent === home) {
    return "~";
  }

  return parent.startsWith(`${home}/`) ? `~${parent.slice(home.length)}` : parent;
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
