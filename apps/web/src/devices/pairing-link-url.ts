export type PairingUrl =
  | { kind: "ok"; url: string; loopback: boolean }
  | { kind: "invalid"; reason: string };

const LOOPBACK = new Set(["localhost", "127.0.0.1", "[::1]", "0.0.0.0"]);

function isLoopback(hostname: string): boolean {
  return LOOPBACK.has(hostname) || hostname.endsWith(".localhost");
}

/* the link a new device opens; the code stays in the fragment */
export function buildPairingUrl(address: string, code: string): PairingUrl {
  let origin: URL;

  try {
    origin = new URL(address.trim());
  } catch {
    return { kind: "invalid", reason: "Enter the address as http://host:port or https://host." };
  }

  if (origin.protocol !== "https:" && origin.protocol !== "http:") {
    return { kind: "invalid", reason: "The address must start with https:// or http://." };
  }

  return {
    kind: "ok",
    url: `${origin.origin}/#pair=${encodeURIComponent(code)}`,
    loopback: isLoopback(origin.hostname),
  };
}
