import { shellPart } from "../../shell/shell-bridge.ts";

import type { Pairing } from "../environment-pairing.ts";

type PairedVault = {
  read(url: string): Promise<string | null>;
  save(url: string, token: string | null): Promise<void>;
};

/* null in browsers */
let active: PairedVault | null = null;
/* tokens the Keychain has confirmed */
const held = new Map<string, string>();

function warn(what: string, error: unknown): void {
  console.warn(`Markhor paired-server token: ${what}: ${String(error)}`);
}

export function enablePairedVault(): boolean {
  active = shellPart<PairedVault>("pairedToken", ["read", "save"]);
  held.clear();
  return active !== null;
}

export function resolvePairedToken(url: string, stored: string): string {
  return stored !== "" ? stored : (held.get(url) ?? "");
}

/* blanks tokens the Keychain already holds */
export function blankHeldTokens(pairings: readonly Pairing[]): Pairing[] {
  return pairings.map((pairing) =>
    held.get(pairing.url) === pairing.token ? { ...pairing, token: "" } : pairing,
  );
}

async function moveToVault(vault: PairedVault, url: string, token: string): Promise<boolean> {
  try {
    await vault.save(url, token);
    return (await vault.read(url)) === token;
  } catch (error) {
    warn("the Keychain refused it, kept in WebView storage", error);
    return false;
  }
}

async function dropUnpaired(vault: PairedVault, pairings: readonly Pairing[]): Promise<void> {
  for (const url of held.keys()) {
    if (pairings.some((pairing) => pairing.url === url)) {
      continue;
    }

    held.delete(url);
    await vault.save(url, null).catch((error: unknown) => warn("could not remove", error));
  }
}

/* true: caller rewrites storage */
export async function settlePairedTokens(pairings: readonly Pairing[]): Promise<boolean> {
  const vault = active;
  let moved = false;

  if (vault === null) {
    return false;
  }

  for (const { url, token } of pairings) {
    if (token !== "" && held.get(url) !== token && (await moveToVault(vault, url, token))) {
      held.set(url, token);
      moved = true;
    }
  }

  await dropUnpaired(vault, pairings);
  return moved;
}

/* fills tokens another window moved to the Keychain */
export async function hydratePairedTokens(pairings: readonly Pairing[]): Promise<void> {
  const vault = active;

  for (const { url, token } of pairings) {
    if (vault === null || token !== "" || held.has(url)) {
      continue;
    }

    try {
      const stored = await vault.read(url);

      if (stored !== null) {
        held.set(url, stored);
      }
    } catch (error) {
      warn("cannot read", error);
    }
  }
}
