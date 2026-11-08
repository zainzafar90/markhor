import { failureMessage } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { ChatFindResults } from "../contract/conversation/chat-find-contract.ts";
import type { FindApi } from "./find-api.ts";
import { matchList, NO_MATCHES, type MatchList } from "./find-matches.ts";
import type { FindStatus } from "./find-types.ts";

export type FindOutcome =
  | { kind: "ok"; results: ChatFindResults }
  | { kind: "rejected"; message: string }
  | { kind: "unreachable"; message: string };

/* floor: blocks from here up are counted locally */
export type ServerMatches = { list: MatchList; floor: number; truncated: boolean };

export const NO_SERVER: ServerMatches = { list: NO_MATCHES, floor: 0, truncated: false };

/* failure lists nothing; local counts cover all */
export function serverOf(outcome: FindOutcome): ServerMatches {
  if (outcome.kind !== "ok") {
    return NO_SERVER;
  }

  const { ordinals, counts, newest_ordinal, truncated } = outcome.results;

  return { list: matchList(ordinals, counts), floor: newest_ordinal, truncated };
}

/* searching and rejected show no matches */
export function countsLocally(status: FindStatus): boolean {
  return status.kind === "ready" || status.kind === "loaded-only";
}

export function statusOf(outcome: FindOutcome): FindStatus {
  switch (outcome.kind) {
    case "ok": {
      return { kind: "ready" };
    }
    case "rejected": {
      return { kind: "rejected", message: outcome.message };
    }
    case "unreachable": {
      return { kind: "loaded-only", message: outcome.message };
    }
  }
}

export type FindSource = {
  api: Pick<FindApi, "findInChat">;
  onUnauthorized(): void;
  retryMs: number;
};

/* restart, lost reply, or older server */
function isTransient(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): boolean {
  return result.kind === "unknown" || result.status >= 500 || result.status === 404;
}

function toOutcome(result: ApiResult<ChatFindResults>, source: FindSource): FindOutcome {
  if (result.kind === "ok") {
    return { kind: "ok", results: result.value };
  }

  const message = failureMessage(result, source.onUnauthorized);

  return isTransient(result) ? { kind: "unreachable", message } : { kind: "rejected", message };
}

/* a read, so one retry is safe */
export async function fetchMatches(
  source: FindSource,
  conversationId: string,
  q: string,
  signal: AbortSignal,
): Promise<FindOutcome | null> {
  const result = await source.api.findInChat(conversationId, q, signal);

  if (signal.aborted) {
    return null;
  }

  const first = toOutcome(result, source);

  if (first.kind !== "unreachable") {
    return first;
  }

  await retryDelay(source.retryMs, signal);

  if (signal.aborted) {
    return null;
  }

  const retried = await source.api.findInChat(conversationId, q, signal);

  return signal.aborted ? null : toOutcome(retried, source);
}

function retryDelay(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const finish = (): void => {
      clearTimeout(timer);
      signal.removeEventListener("abort", finish);
      resolve();
    };
    const timer = setTimeout(finish, ms);

    signal.addEventListener("abort", finish, { once: true });
  });
}
