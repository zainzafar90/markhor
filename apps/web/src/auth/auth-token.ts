import { inMobileApp, mobileShell } from "../shell/mobile-shell.ts";
import { desktopTokenVault, moveTokenToVault, type TokenVault } from "./desktop-token-vault.ts";

const TOKEN_KEY = "markhor.token";
let mobileToken: string | null = null;
/* set only after a verified Keychain move */
let desktop: { vault: TokenVault; token: string | null } | null = null;

export async function initializeMobileToken(): Promise<void> {
  const shell = mobileShell();

  if (shell) {
    mobileToken = await shell.readToken();
  }
}

/* any failure keeps the WebView copy working */
export async function initializeDesktopToken(): Promise<void> {
  const vault = desktopTokenVault();

  if (vault === null) {
    return;
  }

  const moved = await moveTokenToVault(vault, localStorage, TOKEN_KEY);

  if (moved.kind === "kept") {
    console.warn(`Markhor kept its token in WebView storage: ${moved.reason}`);
    return;
  }

  desktop = { vault, token: moved.token };
}

export function readStoredToken(): string | null {
  if (inMobileApp()) {
    return mobileToken;
  }

  if (desktop) {
    return desktop.token;
  }

  try {
    return localStorage.getItem(TOKEN_KEY);
  } catch {
    return null;
  }
}

export async function storeToken(token: string): Promise<void> {
  const next = token.trim();
  const shell = mobileShell();

  if (shell) {
    await shell.storeToken(next);
    mobileToken = next;
    return;
  }

  if (desktop) {
    await desktop.vault.save(next);
    desktop.token = next;
    return;
  }

  localStorage.setItem(TOKEN_KEY, next);
}

/* newer stored token is kept */
export async function clearToken(rejected: string | null = null): Promise<boolean> {
  const shell = mobileShell();

  if (shell) {
    await shell.storeToken(null);
    mobileToken = null;
    return true;
  }

  if (desktop) {
    const current = await desktop.vault.read();

    if (rejected !== null && current !== null && current !== rejected) {
      desktop.token = current;
      return false;
    }

    await desktop.vault.save(null);
    desktop.token = null;
    return true;
  }

  if (rejected !== null && localStorage.getItem(TOKEN_KEY) !== rejected) {
    return false;
  }

  localStorage.removeItem(TOKEN_KEY);
  return true;
}

function adoptLinkedToken(token: string): void {
  if (desktop) {
    desktop.token = token;
    desktop.vault.save(token).catch((error: unknown) => {
      console.error(`Markhor could not save the linked token to the Keychain: ${String(error)}`);
    });
    return;
  }

  if (!inMobileApp()) {
    localStorage.setItem(TOKEN_KEY, token);
  }
}

/* moves #token= into storage, then clears the fragment */
export function adoptFragmentToken(location: Location, history: History): string | null {
  const fragment = new URLSearchParams(location.hash.slice(1));
  const token = fragment.get("token")?.trim();

  if (token) {
    adoptLinkedToken(token);

    history.replaceState(history.state, "", `${location.pathname}${location.search}`);
  }

  return readStoredToken();
}
