import assert from "node:assert/strict";
import { test } from "node:test";

import { withDeviceProof } from "./proof-fetch.ts";
import { browserProofKey } from "./proof-key-store.ts";

const TOKEN = `markhor_a1b2c3d4e5f6_${"ab".repeat(32)}`;

test("without SubtleCrypto the device stays unbound and requests still go out", async () => {
  const saved = Object.getOwnPropertyDescriptor(globalThis, "crypto");
  const info = console.info;
  const lines: unknown[][] = [];

  Object.defineProperty(globalThis, "crypto", { value: {}, configurable: true });
  Object.defineProperty(globalThis, "window", { value: {}, configurable: true });
  Object.defineProperty(globalThis, "location", {
    value: new URL("http://100.64.0.9:7420/"),
    configurable: true,
  });
  console.info = (...args: unknown[]) => void lines.push(args);

  try {
    assert.equal(await browserProofKey("a1b2c3d4e5f6"), null);

    const sent: Headers[] = [];
    const signed = withDeviceProof(async (_input, init) => {
      sent.push(new Headers(init?.headers));
      return new Response("{}");
    });

    await signed("/v1/x", { headers: { Authorization: `Bearer ${TOKEN}` } });
    assert.equal(sent.length, 1);
    assert.equal(sent[0]!.get("DPoP"), null);
    assert.ok(lines.length <= 1);
  } finally {
    console.info = info;
    Reflect.deleteProperty(globalThis, "location");
    Reflect.deleteProperty(globalThis, "window");
    Object.defineProperty(globalThis, "crypto", saved!);
  }
});
