import type { Block } from "../contract/block-contract.ts";
import { userBlockId } from "../contract/block-ids.ts";
import { retryFailedId } from "./resend-retry-id.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export type FailedRetryPlan =
  | { kind: "plain" }
  /* the server resends the files it already holds */
  | { kind: "server"; original: string }
  /* the send names the failed command, so the server resumes only its pause */
  | { kind: "rewind"; sendId: string; original: string }
  | { kind: "refused"; message: string };

/* the original's command id when its run failed or was interrupted */
export function failedRunOf(block: UserBlock): string | null {
  const ended = block.status === "failed" || block.status === "interrupted";

  return ended ? block.command_id : null;
}

/* one identity with the phone: whichever retry lands first wins */
export function planFailedRetry(
  block: UserBlock,
  hasBlock: (blockId: string) => boolean,
): FailedRetryPlan {
  const original = failedRunOf(block);

  if (original === null) {
    return { kind: "plain" };
  }

  const sendId = retryFailedId(original);

  /* a rewind would undo the retry that already ran */
  if (hasBlock(userBlockId(sendId))) {
    return { kind: "refused", message: "This turn was already retried." };
  }

  if ((block.attachments ?? []).length > 0) {
    return { kind: "server", original };
  }

  return { kind: "rewind", sendId, original };
}
