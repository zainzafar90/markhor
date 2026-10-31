import type { Block } from "../contract/run/block-contract.ts";
import type { CommandStatus } from "../contract/run/command-contract.ts";

/* only steers reach these two statuses */
export function isSteerStatus(status: CommandStatus): boolean {
  return status === "steering" || status === "delivered";
}

/* queued, cancelled and steer rows own no turn */
export function isTurnPrompt(
  block: Block | undefined,
): block is Extract<Block, { kind: "user_text" }> {
  if (block?.kind !== "user_text") {
    return false;
  }

  return block.status !== "queued" && block.status !== "cancelled" && !isSteerStatus(block.status);
}
