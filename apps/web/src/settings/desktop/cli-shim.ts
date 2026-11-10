import { shellPart } from "../../shell/shell-bridge.ts";

export type ShimKind = "not_installed" | "installed" | "elsewhere" | "blocked";

export type ShimView = {
  state: { kind: ShimKind; target?: string };
  link: string;
  binary: string;
  path_hint: string | null;
};

export type CliShimPart = {
  state(): Promise<ShimView>;
  install(): Promise<ShimView>;
  remove(): Promise<ShimView>;
};

/* null outside the desktop app */
export function cliShimPart(): CliShimPart | null {
  return shellPart<CliShimPart>("cliShim", ["state", "install", "remove"]);
}

export function shimNote(view: ShimView): string {
  switch (view.state.kind) {
    case "installed":
      return `Installed at ${view.link}.`;
    case "elsewhere":
      return `${view.link} links to ${view.state.target ?? "another file"}.`;
    case "blocked":
      return `${view.link} is a file Markhor did not make, so it is left alone.`;
    case "not_installed":
      return "Run markhor from any terminal. Adds a link; no password needed.";
  }
}

export function shimAction(view: ShimView): "install" | "remove" | null {
  switch (view.state.kind) {
    case "not_installed":
      return "install";
    case "installed":
      return "remove";
    case "elsewhere":
      return "install";
    case "blocked":
      return null;
  }
}
