import { loadPairings, loadRawPairings, savePairings } from "../environment-pairing.ts";
import {
  enablePairedVault,
  hydratePairedTokens,
  settlePairedTokens,
} from "./paired-token-vault.ts";

type PairingStorage = Parameters<typeof loadPairings>[0];

/* Mac only: move tokens at start */
export async function initializePairedTokens(storage: PairingStorage): Promise<void> {
  if (!enablePairedVault()) {
    return;
  }

  const loaded = await reloadPairedTokens(storage);

  if (
    loaded.kind === "ok" &&
    (await settlePairedTokens(loaded.pairings, () => loadRawPairings(storage)))
  ) {
    savePairings(storage, loaded.pairings);
  }
}

/* another window moved or replaced tokens */
export async function reloadPairedTokens(
  storage: PairingStorage,
): Promise<ReturnType<typeof loadPairings>> {
  const stored = loadRawPairings(storage);

  if (stored.kind !== "ok") {
    return stored;
  }

  await hydratePairedTokens(stored.pairings);
  return loadPairings(storage);
}
