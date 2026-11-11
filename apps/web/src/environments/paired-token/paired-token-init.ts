import { loadPairings, savePairings } from "../environment-pairing.ts";
import {
  enablePairedVault,
  hydratePairedTokens,
  settlePairedTokens,
} from "./paired-token-vault.ts";

type PairingStorage = Parameters<typeof loadPairings>[0];

/* Mac only: move tokens at start */
export async function initializePairedTokens(storage: PairingStorage): Promise<void> {
  const stored = loadPairings(storage);

  if (!enablePairedVault() || stored.kind !== "ok") {
    return;
  }

  await hydratePairedTokens(stored.pairings);

  const loaded = loadPairings(storage);

  if (loaded.kind === "ok" && (await settlePairedTokens(loaded.pairings))) {
    savePairings(storage, loaded.pairings);
  }
}
