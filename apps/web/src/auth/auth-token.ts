import { inMobileApp, mobileShell } from "../shell/mobile-shell.ts";

const TOKEN_KEY = "markhor.token";
/* old desktop shells watch this key */
const LEGACY_TOKEN_KEY = "zenro.token";
let mobileToken: string | null = null;

export async function initializeMobileToken(): Promise<void> {
  const shell = mobileShell();

  if (shell) {
    mobileToken = await shell.readToken();
  }
}

export function readStoredToken(): string | null {
  if (inMobileApp()) {
    return mobileToken;
  }

  try {
    return localStorage.getItem(TOKEN_KEY) ?? localStorage.getItem(LEGACY_TOKEN_KEY);
  } catch {
    return null;
  }
}

function writeTokenKeys(token: string): void {
  localStorage.setItem(TOKEN_KEY, token);
  localStorage.setItem(LEGACY_TOKEN_KEY, token);
}

export async function storeToken(token: string): Promise<void> {
  const next = token.trim();
  const shell = mobileShell();

  if (shell) {
    await shell.storeToken(next);
    mobileToken = next;
    return;
  }

  writeTokenKeys(next);
}

export async function clearToken(): Promise<void> {
  const shell = mobileShell();

  if (shell) {
    await shell.storeToken(null);
    mobileToken = null;
    return;
  }

  localStorage.removeItem(TOKEN_KEY);
  localStorage.removeItem(LEGACY_TOKEN_KEY);
}

/* moves #token= into storage, then clears the fragment */
export function adoptFragmentToken(location: Location, history: History): string | null {
  const fragment = new URLSearchParams(location.hash.slice(1));
  const token = fragment.get("token")?.trim();

  if (token) {
    if (!inMobileApp()) {
      writeTokenKeys(token);
    }

    history.replaceState(history.state, "", `${location.pathname}${location.search}`);
  }

  return readStoredToken();
}
