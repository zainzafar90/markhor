import assert from "node:assert/strict";
import { after, before, test } from "node:test";

import type { ProofKey } from "./proof-build.ts";
import { withDeviceProof } from "./proof-fetch.ts";

const TOKEN = `markhor_a1b2c3d4e5f6_${"ab".repeat(32)}`;

let key: ProofKey;

before(async () => {
  const pair = await crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, false, [
    "sign",
  ]);
  const jwk = await crypto.subtle.exportKey("jwk", pair.publicKey);

  key = { privateKey: pair.privateKey, jwk: { kty: "EC", crv: "P-256", x: jwk.x!, y: jwk.y! } };
  Object.defineProperty(globalThis, "location", {
    value: new URL("https://mac.test/chats"),
    configurable: true,
  });
});

after(() => {
  Reflect.deleteProperty(globalThis, "location");
});

function recorder(): { fetcher: typeof fetch; sent: Headers[] } {
  const sent: Headers[] = [];
  const fetcher: typeof fetch = async (_input, init) => {
    sent.push(new Headers(init?.headers));
    return new Response("{}");
  };

  return { fetcher, sent };
}

function claimsOf(proof: string | null): Record<string, unknown> {
  return JSON.parse(Buffer.from(proof!.split(".")[1]!, "base64url").toString("utf8"));
}

test("a same-origin device request gets a fresh proof per send", async () => {
  const { fetcher, sent } = recorder();
  const signed = withDeviceProof(fetcher, async (id) => (id === "a1b2c3d4e5f6" ? key : null));
  const init = { method: "POST", headers: { Authorization: `Bearer ${TOKEN}` } };

  await signed("/v1/conversations?x=1", init);
  await signed("/v1/conversations?x=1", init);

  const [first, second] = sent.map((headers) => claimsOf(headers.get("DPoP")));

  assert.equal(first!.htm, "POST");
  assert.equal(first!.htu, "/v1/conversations?x=1");
  assert.notEqual(first!.jti, second!.jti);
  assert.equal(sent[0]!.get("Authorization"), `Bearer ${TOKEN}`);
});

test("host tokens, other origins and keyless devices stay unsigned", async () => {
  const { fetcher, sent } = recorder();
  const signed = withDeviceProof(fetcher, async () => key);
  const device = { headers: { Authorization: `Bearer ${TOKEN}` } };

  await signed("/v1/conversations", { headers: { Authorization: `Bearer ${"a".repeat(64)}` } });
  await signed("https://other.test/v1/conversations", device);
  await signed("/v1/conversations", {});
  await withDeviceProof(fetcher, async () => null)("/v1/conversations", device);

  assert.deepEqual(
    sent.map((headers) => headers.get("DPoP")),
    [null, null, null, null],
  );
});

test("a signing failure fails the send instead of going unsigned", async () => {
  const { fetcher, sent } = recorder();
  const broken = withDeviceProof(fetcher, async () => {
    throw new Error("no key");
  });

  await assert.rejects(
    broken("/v1/conversations", { headers: { Authorization: `Bearer ${TOKEN}` } }),
  );
  assert.equal(sent.length, 0);
});
