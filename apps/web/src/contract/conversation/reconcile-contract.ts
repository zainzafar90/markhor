import { readExact } from "../contract-reader.ts";

export const RECONCILE_OUTCOMES = ["not_started", "completed", "interrupted", "unknown"] as const;

export type ReconcileOutcome = (typeof RECONCILE_OUTCOMES)[number];

export type Reconciled = { outcome: ReconcileOutcome; evidence: string };

export function readReconciled(value: unknown, path: string): Reconciled {
  const data = readExact(value, path, ["outcome", "evidence"]);

  return { outcome: data.oneOf("outcome", RECONCILE_OUTCOMES), evidence: data.str("evidence") };
}
