import { buildProof, deviceIdOf, newJti, type ProofKey } from "./proof-build.ts";
import { browserProofKey } from "./proof-key-store.ts";

export type ProofKeyFor = (deviceId: string) => Promise<ProofKey | null>;

const BEARER = /^Bearer (\S+)$/;

/* same origin only: other servers may predate proofs */
async function signedHeaders(
  input: RequestInfo | URL,
  init: RequestInit | undefined,
  keyFor: ProofKeyFor,
): Promise<Headers | null> {
  if (typeof location === "undefined" || !(typeof input === "string" || input instanceof URL)) {
    return null;
  }

  const url = new URL(input, location.href);
  const headers = new Headers(init?.headers);
  const token = BEARER.exec(headers.get("Authorization") ?? "")?.[1];
  const deviceId = token === undefined ? null : deviceIdOf(token);

  if (token === undefined || deviceId === null || url.origin !== location.origin) {
    return null;
  }

  const key = await keyFor(deviceId);

  if (key === null) {
    return null;
  }

  const request = { method: init?.method ?? "GET", url, token, nowMs: Date.now(), jti: newJti() };

  headers.set("DPoP", await buildProof(key, request));

  return headers;
}

/* signs each send, so a retry never replays */
export function withDeviceProof(
  fetcher: typeof fetch,
  keyFor: ProofKeyFor = browserProofKey,
): typeof fetch {
  return async (input, init) => {
    const headers = await signedHeaders(input, init, keyFor);

    return headers === null ? fetcher(input, init) : fetcher(input, { ...init, headers });
  };
}
