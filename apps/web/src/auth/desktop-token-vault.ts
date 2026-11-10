import { shellPart } from "../shell/shell-bridge.ts";

/* null token removes the Keychain item */
export type TokenVault = {
  read(): Promise<string | null>;
  save(token: string | null): Promise<void>;
};

type TokenStorage = Pick<Storage, "getItem" | "removeItem">;

export type VaultMove = { kind: "moved"; token: string | null } | { kind: "kept"; reason: string };

export function desktopTokenVault(): TokenVault | null {
  return shellPart<TokenVault>("token", ["read", "save"]);
}

function reasonOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/* clear the stored copy only after read-back matches */
export async function moveTokenToVault(
  vault: TokenVault,
  storage: TokenStorage,
  key: string,
): Promise<VaultMove> {
  const stored = storage.getItem(key);

  if (stored === null) {
    return { kind: "moved", token: await vault.read() };
  }

  try {
    await vault.save(stored);

    if ((await vault.read()) !== stored) {
      return { kind: "kept", reason: "the Keychain read-back did not match" };
    }
  } catch (error) {
    return { kind: "kept", reason: `the Keychain refused the token: ${reasonOf(error)}` };
  }

  try {
    storage.removeItem(key);
  } catch (error) {
    return { kind: "kept", reason: `the stored copy could not be cleared: ${reasonOf(error)}` };
  }

  return { kind: "moved", token: stored };
}
