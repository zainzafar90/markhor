import type { Tone } from "../agents/agent-card-model.ts";
import type {
  AntigravityProblem,
  AntigravityStatus,
  AntigravityView,
} from "../contract/agent/antigravity-contract.ts";

export type AntigravityAction = "install" | "sign-in" | "cancel" | "check" | "none";

export type AntigravityRow = {
  label: string;
  tone: Tone;
  action: AntigravityAction;
  actionLabel: string;
  /* one plain line under the row, or null */
  note: string | null;
};

const LABEL: Record<AntigravityStatus, string> = {
  unsupported: "Not available",
  not_installed: "Not installed",
  installing: "Installing…",
  signed_out: "Signed out",
  signing_in: "Waiting for Google…",
  ready: "Ready",
  unknown: "Unknown",
};

const TONE: Record<AntigravityStatus, Tone> = {
  unsupported: "muted",
  not_installed: "muted",
  installing: "warn",
  signed_out: "warn",
  signing_in: "warn",
  ready: "ok",
  unknown: "bad",
};

const ACTION: Record<AntigravityStatus, [AntigravityAction, string]> = {
  unsupported: ["none", ""],
  not_installed: ["install", "Install"],
  installing: ["cancel", "Cancel"],
  signed_out: ["sign-in", "Sign in with Google"],
  signing_in: ["cancel", "Cancel"],
  ready: ["none", ""],
  unknown: ["check", "Check again"],
};

const PROBLEM_NOTE: Record<AntigravityProblem, string> = {
  download_failed: "The download failed. Check your connection and try again.",
  checksum_mismatch: "The download did not match Google's checksum, so it was not installed.",
  archive_invalid: "The download was not a valid Antigravity release.",
  disk_failed: "Markhor could not write to its data folder.",
  sign_in_failed: "Sign-in did not finish. Try again.",
  sign_in_timed_out: "Sign-in timed out. Try again.",
};

const UNSUPPORTED_NOTE = "Google offers no Antigravity download for this computer.";
const RESTART_NOTE = "Restart Markhor to use Antigravity in chats.";

const INSTALLED: readonly AntigravityStatus[] = ["signed_out", "ready", "unknown"];

function noteOf(view: AntigravityView): string | null {
  if (view.status === "unsupported") {
    return UNSUPPORTED_NOTE;
  }

  if (view.problem !== null) {
    return PROBLEM_NOTE[view.problem];
  }

  return INSTALLED.includes(view.status) && !view.loaded ? RESTART_NOTE : null;
}

export function antigravityRow(view: AntigravityView): AntigravityRow {
  const [action, actionLabel] = ACTION[view.status];

  return {
    label: LABEL[view.status],
    tone: TONE[view.status],
    action,
    actionLabel,
    note: noteOf(view),
  };
}

export function isAntigravityBusy(view: AntigravityView | undefined): boolean {
  return view?.status === "installing" || view?.status === "signing_in";
}
