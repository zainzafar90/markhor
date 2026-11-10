import assert from "node:assert/strict";
import { test } from "node:test";

import {
  base64Url,
  buildProof,
  deviceIdOf,
  newJti,
  proofPath,
  type ProofKey,
} from "./proof-build.ts";

const TOKEN = `markhor_a1b2c3d4e5f6_${"ab".repeat(32)}`;
const ECDSA = { name: "ECDSA", hash: "SHA-256" };

async function testKey(): Promise<{ key: ProofKey; publicKey: CryptoKey }> {
  const pair = await crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, false, [
    "sign",
    "verify",
  ]);
  const jwk = await crypto.subtle.exportKey("jwk", pair.publicKey);

  return {
    key: { privateKey: pair.privateKey, jwk: { kty: "EC", crv: "P-256", x: jwk.x!, y: jwk.y! } },
    publicKey: pair.publicKey,
  };
}

function decodeSegment(segment: string): unknown {
  return JSON.parse(Buffer.from(segment, "base64url").toString("utf8"));
}

test("a proof carries the request, the time, a jti and the token hash, signed", async () => {
  const { key, publicKey } = await testKey();
  const url = new URL("https://mac.test/v1/events?after=3#ignored");
  const proof = await buildProof(key, {
    method: "get",
    url,
    token: TOKEN,
    nowMs: 1_800_000_000_999,
    jti: "0123456789abcdef0123",
  });
  const [header, claims, signature] = proof.split(".");
  const tokenHash = Buffer.from(await crypto.subtle.digest("SHA-256", Buffer.from(TOKEN)));

  assert.deepEqual(decodeSegment(header!), { typ: "dpop+jwt", alg: "ES256", jwk: key.jwk });
  assert.deepEqual(decodeSegment(claims!), {
    htm: "GET",
    htu: "/v1/events?after=3",
    iat: 1_800_000_000,
    jti: "0123456789abcdef0123",
    ath: tokenHash.toString("base64url"),
  });
  assert.equal(proof.includes(TOKEN), false);

  const signed = Buffer.from(`${header}.${claims}`);
  const raw = Buffer.from(signature!, "base64url");

  assert.equal(raw.length, 64);
  assert.equal(await crypto.subtle.verify(ECDSA, publicKey, raw, signed), true);
  assert.equal(await crypto.subtle.verify(ECDSA, publicKey, raw, Buffer.from("x")), false);
});

test("only device tokens name a device", () => {
  assert.equal(deviceIdOf(TOKEN), "a1b2c3d4e5f6");

  for (const other of ["a".repeat(64), "markhor_abc_def", `${TOKEN}0`, ""]) {
    assert.equal(deviceIdOf(other), null, other);
  }
});

test("the proof path keeps the query and drops the fragment", () => {
  assert.equal(proofPath(new URL("http://mac.test/v1/a%20b?x=1&y=2#z")), "/v1/a%20b?x=1&y=2");
  assert.equal(proofPath(new URL("http://mac.test/v1/x")), "/v1/x");
});

test("base64url has no padding and jtis differ", () => {
  assert.equal(base64Url(new Uint8Array([251, 255])), "-_8");

  const jti = newJti();

  assert.match(jti, /^[A-Za-z0-9_-]{22}$/);
  assert.notEqual(jti, newJti());
});
