import { loadPairings, savePairings, type Pairing } from "./environment-pairing.ts";

export type EditResult =
  | { kind: "saved"; pairings: Pairing[] }
  | { kind: "failed"; reason: string };

type PairingStorage = Parameters<typeof loadPairings>[0];

/* fallback is used when storage is unreadable */
export function editPairings(
  storage: PairingStorage,
  fallback: readonly Pairing[],
  edit: (current: readonly Pairing[]) => Pairing[],
): EditResult {
  const stored = loadPairings(storage);
  const next = edit(stored.kind === "ok" ? stored.pairings : fallback);

  return savePairings(storage, next)
    ? { kind: "saved", pairings: next }
    : { kind: "failed", reason: "This browser didn't save the change." };
}
