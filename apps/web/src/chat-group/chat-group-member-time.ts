import type { ConversationStatus } from "../contract/conversation/conversation-contract.ts";
import { formatElapsed } from "../transcript/run/transcript-run-clock.ts";

const ACTIVE: readonly ConversationStatus[] = ["running", "queued"];

export function isMemberActive(status: ConversationStatus): boolean {
  return ACTIVE.includes(status);
}

export function runningTimeText(startedAt: string, now: number): string | null {
  const start = Date.parse(startedAt);

  return Number.isNaN(start) ? null : `Running ${formatElapsed(now - start)}`;
}

export function tookTimeText(startedAt: string, lastActivityAt: string): string | null {
  const start = Date.parse(startedAt);
  const last = Date.parse(lastActivityAt);

  return Number.isNaN(start) || Number.isNaN(last) ? null : `Took ${formatElapsed(last - start)}`;
}
