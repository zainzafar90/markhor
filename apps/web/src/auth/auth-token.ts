const TOKEN_KEY = "zenro.token";

export function readStoredToken(): string | null {
  try {
    return localStorage.getItem(TOKEN_KEY);
  } catch {
    return null;
  }
}

export function storeToken(token: string): void {
  localStorage.setItem(TOKEN_KEY, token.trim());
}

export function clearToken(): void {
  localStorage.removeItem(TOKEN_KEY);
}

/* moves #token= into storage, then clears the fragment */
export function adoptFragmentToken(location: Location, history: History): string | null {
  const fragment = new URLSearchParams(location.hash.slice(1));
  const token = fragment.get("token")?.trim();

  if (token) {
    storeToken(token);
    history.replaceState(history.state, "", `${location.pathname}${location.search}`);
  }

  return readStoredToken();
}
