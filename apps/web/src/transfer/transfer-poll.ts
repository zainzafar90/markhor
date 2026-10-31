import type { TransferView } from "../contract/transfer/transfer-contract.ts";
import { isSettled } from "./transfer-progress.ts";

export const POLL_MS = 1_000;

export const RESOLVE_MS = 10_000;

export type PollStep = "stop" | "poll" | "resolve";

/* an unknown move also asks the hub to resolve, every RESOLVE_MS */
export function pollStep(input: {
  view: TransferView;
  now: number;
  lastResolveAt: number | null;
}): PollStep {
  const { view, now, lastResolveAt } = input;

  if (isSettled(view)) {
    return "stop";
  }

  const due = lastResolveAt === null || now - lastResolveAt >= RESOLVE_MS;

  return view.state === "unknown" && due ? "resolve" : "poll";
}
