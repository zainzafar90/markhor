import { shellPart } from "../../shell/shell-bridge.ts";

import type { Pairing, StoredPairings } from "../environment-pairing.ts";

type PairedVault = {
  read(url: string): Promise<string | null>;
  /* expected: delete only while it still holds it */
  save(url: string, token: string | null, expected?: string): Promise<void>;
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

export function withHeldTokens(pairings: readonly Pairing[]): Pairing[] {
  return pairings.map((pairing) =>
    pairing.token === "" ? { ...pairing, token: held.get(pairing.url) ?? "" } : pairing,
  );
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

/* re-reads storage per delete: another window may re-pair */
async function dropUnpaired(vault: PairedVault, saved: () => StoredPairings): Promise<void> {
  for (const [url, token] of held) {
    const now = saved();

    if (now.kind !== "ok") {
      warn("kept Keychain entries, pairings unreadable", now.reason);
      return;
    }

    if (now.pairings.some((pairing) => pairing.url === url)) {
      continue;
    }

    held.delete(url);
    await vault.save(url, null, token).catch((error: unknown) => warn("could not remove", error));
  }
}

function savedToken(saved: StoredPairings, url: string): string | null {
  return saved.kind === "ok"
    ? (saved.pairings.find((pairing) => pairing.url === url)?.token ?? null)
    : null;
}

/* reads storage per write: never restores older tokens */
async function settleNow(saved: () => StoredPairings): Promise<boolean> {
  const vault = active;
  const start = saved();
  let moved = false;

  if (vault === null) {
    return false;
  }

  for (const { url, token } of start.kind === "ok" ? start.pairings : []) {
    if (
      token !== "" &&
      held.get(url) !== token &&
      savedToken(saved(), url) === token &&
      (await moveToVault(vault, url, token))
    ) {
      held.set(url, token);
      moved = true;
    }
  }

  await dropUnpaired(vault, saved);
  return moved;
}

/* one at a time: overlaps deleted live tokens */
let settling: Promise<boolean> = Promise.resolve(false);

/* absent in Node and insecure pages */
function acrossWindows(run: () => Promise<boolean>): Promise<boolean> {
  const locks: LockManager | undefined = globalThis.navigator?.locks;

  return locks === undefined ? run() : locks.request("markhor-paired-tokens", run);
}

/* true: caller rewrites storage */
export function settlePairedTokens(saved: () => StoredPairings): Promise<boolean> {
  const run = settling.then(() => acrossWindows(() => settleNow(saved)));

  settling = run.catch(() => false);
  return run;
}

/* fills tokens another window moved to the Keychain */
export async function hydratePairedTokens(pairings: readonly Pairing[]): Promise<void> {
  const vault = active;

  for (const { url, token } of pairings) {
    if (vault === null || token !== "") {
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
