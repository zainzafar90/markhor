import type { TransferView } from "../contract/transfer/transfer-contract.ts";

export type RunState =
  | { kind: "idle" }
  /* reading a move already running on hub */
  | { kind: "loading" }
  | { kind: "starting" }
  /* recover: the move whose read failed; null for a start */
  | { kind: "failed"; message: string; recover: string | null }
  | { kind: "tracking"; view: TransferView; problem: string | null };

export function readFailure(transferId: string, message: string): RunState & { kind: "failed" } {
  return { kind: "failed", message, recover: transferId };
}

export function startFailure(message: string): RunState & { kind: "failed" } {
  return { kind: "failed", message, recover: null };
}
