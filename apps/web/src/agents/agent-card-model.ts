import type {
  AgentCliStatus,
  AgentCliView,
  AgentUpdateView,
} from "../contract/agent-cli-contract.ts";
import type { TerminalPermission } from "../contract/terminal-contract.ts";

export type Tone = "ok" | "warn" | "bad" | "muted";

export const STATUS_LABEL: Record<AgentCliStatus, string> = {
  ready: "Ready",
  not_installed: "Not installed",
  too_old: "Too old",
  signed_out: "Signed out",
  unknown: "Unknown",
};

const STATUS_TONE: Record<AgentCliStatus, Tone> = {
  ready: "ok",
  not_installed: "muted",
  too_old: "warn",
  signed_out: "warn",
  unknown: "bad",
};

export function statusTone(status: AgentCliStatus): Tone {
  return STATUS_TONE[status];
}

/* what the card says about the binary and its version */
export function versionLine(view: AgentCliView): string {
  if (view.version === null) {
    return view.binary_path === null ? "No binary found" : "Version unknown";
  }

  if (view.status === "too_old") {
    return `${view.version} · needs ${view.minimum_version} or newer`;
  }

  return view.version;
}

/* the account label, or each provider the CLI listed */
export function accountLine(view: AgentCliView): string | null {
  if (view.sign_in !== "signed_in") {
    return null;
  }

  if (view.account !== null) {
    return `Signed in as ${view.account}`;
  }

  const names = view.providers
    .filter((provider) => provider.state === "signed_in")
    .map((provider) => provider.provider);

  return names.length === 0 ? "Signed in" : `Signed in: ${names.join(", ")}`;
}

export function isUpdating(update: AgentUpdateView | null): boolean {
  return update?.outcome === "running";
}

/* an update needs a binary the server would run, and none already running */
export function canUpdate(view: AgentCliView, update: AgentUpdateView | null): boolean {
  return view.binary_path !== null && !isUpdating(update);
}

export function updateLine(update: AgentUpdateView): string {
  switch (update.outcome) {
    case "running": {
      return "Updating…";
    }
    case "updated": {
      const from = update.from_version ?? "unknown";

      return `Updated ${from} → ${update.to_version ?? "unknown"}`;
    }
    case "already_latest": {
      return `Already the latest (${update.to_version ?? "unknown"})`;
    }
    case "failed": {
      const code = update.exit_code === null ? "" : ` (exit ${update.exit_code})`;
      const why = update.last_line === null ? "" : `: ${update.last_line}`;

      return `Update failed${code}${why}`;
    }
    case "unknown": {
      return update.last_line ?? "The update may have finished. Refresh to check.";
    }
  }
}

/* a command for a terminal tab, or the words to run it on the host */
export type LinePlan =
  | { kind: "none" }
  | { kind: "checking" }
  | { kind: "terminal"; chatId: string; command: string }
  | { kind: "host"; command: string; why: string };

/* unavailable: the terminal answer never came, as through the hub */
export type TerminalAnswer = TerminalPermission | "unavailable";

const HOST_WHY: Record<Exclude<TerminalAnswer, "allowed">, string> = {
  device_off: "The terminal is off for this device.",
  public_bind: "Terminals are off while the server allows a public bind.",
  unavailable: "No terminal is reachable from this page.",
};

function linePlan(
  command: string,
  permission: TerminalAnswer | null,
  chatId: string | null,
): LinePlan {
  if (permission === null) {
    return { kind: "checking" };
  }

  if (permission !== "allowed") {
    return { kind: "host", command, why: HOST_WHY[permission] };
  }

  if (chatId === null) {
    return { kind: "host", command, why: "Open a chat on this server to use its terminal." };
  }

  return { kind: "terminal", chatId, command };
}

/* sign-in runs the CLI's own login in a terminal; else the host runs it */
export function signInPlan(
  view: AgentCliView,
  permission: TerminalAnswer | null,
  chatId: string | null,
): LinePlan {
  if (view.binary_path === null || view.status === "too_old" || view.sign_in === "signed_in") {
    return { kind: "none" };
  }

  return linePlan(view.login_command, permission, chatId);
}

/* install is put on the prompt line and never run for the person */
export function installPlan(
  view: AgentCliView,
  permission: TerminalAnswer | null,
  chatId: string | null,
): LinePlan {
  if (view.status !== "not_installed" || view.install_command === null) {
    return { kind: "none" };
  }

  return linePlan(view.install_command, permission, chatId);
}
