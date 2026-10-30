export type PairInput =
  | { kind: "code"; code: string }
  | { kind: "token"; token: string }
  | { kind: "invalid"; reason: string };

export const OTHER_SERVER_REASON = "That link is for another server. Open it there instead.";

export const SWITCH_HINT = "Use Markhor › Switch Server › Add Server… to pair another server.";

export function reasonHint(reason: string | null, desktop: boolean): string | null {
  return desktop && reason === OTHER_SERVER_REASON ? SWITCH_HINT : null;
}

/* a pasted link or a raw token */
export function readPairInput(text: string, currentOrigin: string): PairInput {
  const trimmed = text.trim();

  if (!/^https?:\/\//i.test(trimmed)) {
    return { kind: "token", token: trimmed };
  }

  let url: URL;

  try {
    url = new URL(trimmed);
  } catch {
    return { kind: "invalid", reason: "That link is not valid. Paste the whole link." };
  }

  if (url.origin !== currentOrigin) {
    return { kind: "invalid", reason: OTHER_SERVER_REASON };
  }

  const fragment = new URLSearchParams(url.hash.slice(1));
  const code = fragment.get("pair")?.trim() ?? "";
  const token = fragment.get("token")?.trim() ?? "";

  if (code !== "") {
    return { kind: "code", code };
  }

  if (token !== "") {
    return { kind: "token", token };
  }

  return { kind: "invalid", reason: "The link has no #pair= or #token= part." };
}
