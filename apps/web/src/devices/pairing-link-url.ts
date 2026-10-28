export type PairingUrl =
  | { kind: "ok"; url: string; loopback: boolean }
  | { kind: "invalid"; reason: string };

const LOOPBACK = new Set(["localhost", "127.0.0.1", "[::1]", "0.0.0.0"]);

function isLoopback(hostname: string): boolean {
  return LOOPBACK.has(hostname) || hostname.endsWith(".localhost");
}

function parseOrigin(address: string): { origin: URL } | { reason: string } {
  let origin: URL;

  try {
    origin = new URL(address.trim());
  } catch {
    return { reason: "Enter the address as http://host:port or https://host." };
  }

  if (origin.protocol !== "https:" && origin.protocol !== "http:") {
    return { reason: "The address must start with https:// or http://." };
  }

  return { origin };
}

/* null when the address can carry a link; checked before a link is made */
export function pairingAddressProblem(address: string): string | null {
  const parsed = parseOrigin(address);

  return "reason" in parsed ? parsed.reason : null;
}

/* the link a new device opens; the code stays in the fragment */
export function buildPairingUrl(address: string, code: string): PairingUrl {
  const parsed = parseOrigin(address);

  if ("reason" in parsed) {
    return { kind: "invalid", reason: parsed.reason };
  }

  return {
    kind: "ok",
    url: `${parsed.origin.origin}/#pair=${encodeURIComponent(code)}`,
    loopback: isLoopback(parsed.origin.hostname),
  };
}
