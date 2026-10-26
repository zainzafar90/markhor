import type { ConversationStatus } from "../contract/conversation-contract.ts";
import { formatElapsed } from "../transcript/transcript-run-clock.ts";

const ACTIVE: readonly ConversationStatus[] = ["running", "queued"];

export function memberTimeText(
  status: ConversationStatus,
  startedAt: string,
  lastActivityAt: string,
  now: number,
): string | null {
  const start = Date.parse(startedAt);
  const last = Date.parse(lastActivityAt);

  if (Number.isNaN(start) || Number.isNaN(last)) {
    return null;
  }

  return ACTIVE.includes(status)
    ? `Running ${formatElapsed(now - start)}`
    : `Took ${formatElapsed(last - start)}`;
}
