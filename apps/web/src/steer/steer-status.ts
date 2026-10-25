import type { CommandStatus } from "../contract/command-contract.ts";

/* only steers reach these two statuses */
export function isSteerStatus(status: CommandStatus): boolean {
  return status === "steering" || status === "delivered";
}
