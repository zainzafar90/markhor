import type { Block } from "../contract/run/block-contract.ts";
import { userBlockId } from "../contract/run/block-ids.ts";
import { retryFailedId } from "./resend-retry-id.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export type FailedRetryPlan =
  | { kind: "plain" }
  /* the server resends the files it already holds */
  | { kind: "server"; original: string }
  | { kind: "rewind"; sendId: string; original: string }
  | { kind: "refused"; message: string };

export function failedRunOf(block: UserBlock): string | null {
  const ended = block.status === "failed" || block.status === "interrupted";

  return ended ? block.command_id : null;
}

/* shared identity with phone: first retry wins */
export function planFailedRetry(
  block: UserBlock,
  hasBlock: (blockId: string) => boolean,
): FailedRetryPlan {
  const original = failedRunOf(block);

  if (original === null) {
    return { kind: "plain" };
  }

  const sendId = retryFailedId(original);

  /* a rewind would undo the retry already run */
  if (hasBlock(userBlockId(sendId))) {
    return { kind: "refused", message: "This turn was already retried." };
  }

  if ((block.attachments ?? []).length > 0) {
    return { kind: "server", original };
  }

  return { kind: "rewind", sendId, original };
}
