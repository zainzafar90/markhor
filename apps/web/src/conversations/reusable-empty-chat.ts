import type { CreationRequest } from "./use-conversation-creator.ts";

export type EmptyCandidate = {
  id: string;
  request: CreationRequest;
  /* server has not confirmed it yet */
  creating: boolean;
  failed: boolean;
  /* a send was queued from this session */
  sent: boolean;
  /* null: not in the list */
  summary: {
    status: string;
    output_seq: number;
    archived: boolean;
    last_run_outcome?: unknown;
  } | null;
};

const PLACE_KEYS = [
  "envKey",
  "projectId",
  "harness",
  "mode",
  "acpAgent",
  "base",
  "branch",
  "reuseWorktree",
] as const;

function samePlace(left: CreationRequest, right: CreationRequest): boolean {
  return PLACE_KEYS.every((key) => left[key] === right[key]);
}

function untouched(candidate: EmptyCandidate): boolean {
  if (candidate.failed || candidate.sent) {
    return false;
  }

  const { summary } = candidate;

  if (summary === null) {
    return candidate.creating;
  }

  return (
    !summary.archived &&
    summary.status === "idle" &&
    summary.output_seq === 0 &&
    summary.last_run_outcome === undefined
  );
}

/* the empty chat to open instead of creating one; null: create */
export function findEmptyChat(
  request: CreationRequest,
  candidates: readonly EmptyCandidate[],
): string | null {
  return candidates.find((item) => samePlace(item.request, request) && untouched(item))?.id ?? null;
}
