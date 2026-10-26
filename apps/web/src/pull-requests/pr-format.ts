import type { PrState } from "../contract/git-status-contract.ts";
import type {
  Mergeable,
  PrCut,
  PrReason,
  ReviewDecision,
} from "../contract/pull-request-facts-contract.ts";

export const UNKNOWN = "unknown";

/* only http and https ever become a link */
export function safeHttpUrl(url: string | null): string | null {
  if (url === null) {
    return null;
  }

  try {
    const parsed = new URL(url);

    return parsed.protocol === "https:" || parsed.protocol === "http:" ? parsed.href : null;
  } catch {
    return null;
  }
}

export function cutText(label: string, cut: PrCut): string | null {
  return cut.shown < cut.total ? `showing ${cut.shown} of ${cut.total} ${label}` : null;
}

export function shortSha(sha: string): string {
  return sha === "" ? UNKNOWN : sha.slice(0, 7);
}

const DECISIONS: Record<ReviewDecision, string> = {
  approved: "Approved",
  changes_requested: "Changes requested",
  review_required: "Review required",
  not_required: "No review required",
};

export function decisionText(decision: ReviewDecision | null): string {
  return decision === null ? UNKNOWN : DECISIONS[decision];
}

const MERGEABLE: Record<Mergeable, string> = {
  clean: "No conflicts",
  conflicting: "Conflicts with base",
  unknown: UNKNOWN,
};

export function mergeableText(mergeable: Mergeable): string {
  return MERGEABLE[mergeable];
}

const REASONS: Record<PrReason, string> = {
  checks_failing: "Checks failing",
  changes_requested: "Changes requested",
  review_requested: "Review requested",
  conflicts_with_base: "Conflicts with base",
  ready_to_merge: "Ready to merge",
};

export function reasonText(reason: PrReason | null): string | null {
  return reason === null ? null : REASONS[reason];
}

const STATES: Record<PrState, string> = {
  open: "Open",
  draft: "Draft",
  merged: "Merged",
  closed: "Closed",
};

export function stateText(state: PrState): string {
  return STATES[state];
}

/* null counts are unknown, never zero */
export function countsText(
  additions: number | null,
  deletions: number | null,
  files: number | null,
): string {
  if (additions === null || deletions === null) {
    return "unknown changes";
  }

  const count = files === null ? `${UNKNOWN} files` : `${files} ${files === 1 ? "file" : "files"}`;

  return `+${additions} −${deletions} · ${count}`;
}

export function ageText(iso: string, now: number): string {
  const at = Date.parse(iso);

  if (Number.isNaN(at)) {
    return UNKNOWN;
  }

  const seconds = Math.max(0, Math.round((now - at) / 1000));

  if (seconds < 45) {
    return "just now";
  }

  const minutes = Math.round(seconds / 60);

  if (minutes < 60) {
    return `${minutes} min ago`;
  }

  const hours = Math.round(minutes / 60);

  return hours < 48 ? `${hours} h ago` : `${Math.round(hours / 24)} d ago`;
}

export function durationText(ms: number | null): string {
  if (ms === null) {
    return UNKNOWN;
  }

  if (ms < 1000) {
    return "<1s";
  }

  const seconds = Math.round(ms / 1000);

  return seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
}
