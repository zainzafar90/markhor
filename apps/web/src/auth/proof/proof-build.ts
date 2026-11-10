/* ported from T3 Code (MIT): packages/client-runtime/src/relay/dpopProof.ts */
export type ProofJwk = { kty: "EC"; crv: "P-256"; x: string; y: string };

export type ProofKey = { privateKey: CryptoKey; jwk: ProofJwk };

export type ProofRequest = {
  method: string;
  url: URL;
  token: string;
  nowMs: number;
  jti: string;
};

const DEVICE_TOKEN = /^markhor_([0-9a-f]{12})_[0-9a-f]{64}$/;
const JTI_BYTES = 16;
const encoder = new TextEncoder();

/* null: host token or not a device token */
export function deviceIdOf(token: string): string | null {
  return DEVICE_TOKEN.exec(token)?.[1] ?? null;
}

export function base64Url(bytes: Uint8Array): string {
  let binary = "";

  for (const byte of bytes) {
    binary += String.fromCharCode(byte);
  }

  return btoa(binary).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
}

/* server compares path and query as sent */
export function proofPath(url: URL): string {
  return `${url.pathname}${url.search}`;
}

export function newJti(): string {
  return base64Url(crypto.getRandomValues(new Uint8Array(JTI_BYTES)));
}

function encodeJson(value: unknown): string {
  return base64Url(encoder.encode(JSON.stringify(value)));
}

async function sha256Url(text: string): Promise<string> {
  return base64Url(new Uint8Array(await crypto.subtle.digest("SHA-256", encoder.encode(text))));
}

/* compact ES256 JWS; WebCrypto signs raw r||s */
export async function buildProof(key: ProofKey, request: ProofRequest): Promise<string> {
  const header = encodeJson({ typ: "dpop+jwt", alg: "ES256", jwk: key.jwk });
  const claims = encodeJson({
    htm: request.method.toUpperCase(),
    htu: proofPath(request.url),
    iat: Math.floor(request.nowMs / 1_000),
    jti: request.jti,
    ath: await sha256Url(request.token),
  });
  const signature = await crypto.subtle.sign(
    { name: "ECDSA", hash: "SHA-256" },
    key.privateKey,
    encoder.encode(`${header}.${claims}`),
  );

  return `${header}.${claims}.${base64Url(new Uint8Array(signature))}`;
}
