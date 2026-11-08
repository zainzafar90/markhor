import type { QueueSkipReason } from "../contract/run/block-contract.ts";

export const QUEUE_SKIP_TEXT: Record<QueueSkipReason, string> = {
  folder_busy: "Waiting: another operation is using this folder.",
  restore_blocked: "Waiting: a failed restore must be repaired first.",
};

export function queueSkipText(reason: QueueSkipReason | null): string | null {
  return reason === null ? null : QUEUE_SKIP_TEXT[reason];
}
