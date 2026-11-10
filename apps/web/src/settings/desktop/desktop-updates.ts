import { shellPart } from "../../shell/shell-bridge.ts";

export type UpdateState =
  | { kind: "not_set_up" | "idle" | "checking" | "up_to_date" }
  | { kind: "available"; version: string; notes: string | null }
  | { kind: "downloading" | "ready"; version: string }
  | { kind: "failed"; reason: string };

export type UpdatesPart = {
  state(): Promise<UpdateState>;
  check(): Promise<UpdateState>;
  install(): Promise<UpdateState>;
  restart(): Promise<void>;
};

/* null outside the desktop app */
export function updatesPart(): UpdatesPart | null {
  return shellPart<UpdatesPart>("updater", ["state", "check", "install", "restart"]);
}

export function updateNote(state: UpdateState): string {
  switch (state.kind) {
    case "not_set_up":
      return "Updates are not set up in this build.";
    case "idle":
      return "Checked once when the app opens.";
    case "checking":
      return "Checking for updates…";
    case "up_to_date":
      return "Markhor is up to date.";
    case "available":
      return state.notes === null
        ? `Version ${state.version} is available.`
        : `Version ${state.version} is available. ${state.notes}`;
    case "downloading":
      return `Downloading version ${state.version}…`;
    case "ready":
      return `Version ${state.version} is installed. Restart to use it.`;
    case "failed":
      return state.reason;
  }
}

/* null means no action fits this state */
export function updateAction(state: UpdateState): "check" | "install" | "restart" | null {
  switch (state.kind) {
    case "idle":
    case "up_to_date":
    case "failed":
      return "check";
    case "available":
      return "install";
    case "ready":
      return "restart";
    default:
      return null;
  }
}

/* refresh must not undo work this window started */
export function keepBusy(prev: UpdateState | null, next: UpdateState, owned: boolean): UpdateState {
  return owned && (prev?.kind === "checking" || prev?.kind === "downloading") ? prev : next;
}

export const ACTION_LABEL = {
  check: "Check for updates",
  install: "Download and install",
  restart: "Restart",
} as const;
