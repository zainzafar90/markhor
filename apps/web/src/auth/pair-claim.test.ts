import assert from "node:assert/strict";
import { test } from "node:test";

import { claimPairing } from "./pair-claim.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";

test("a pairing code becomes this device's own token", async () => {
  const sent: string[] = [];
  const result = await claimPairing("http://mac:7420", "c0de", async (url, init) => {
    sent.push(`${String(url)} ${String(init?.body)}`);

    const body = { environment_id: ENV, device_id: "a1b2c3d4e5f6", token: "markhor_x" };

    return new Response(JSON.stringify(body), { status: 200 });
  });

  assert.deepEqual(result, { kind: "paired", token: "markhor_x" });
  assert.deepEqual(sent, ['http://mac:7420/v1/pair {"code":"c0de"}']);
});

test("a used or expired link is refused with the server's words", async () => {
  const message = "this pairing link was used or has expired; run markhor pair again";
  const body = { environment_id: ENV, error: "unauthorized", message };
  const result = await claimPairing(
    "",
    "c0de",
    async () => new Response(JSON.stringify(body), { status: 401 }),
  );

  assert.deepEqual(result, {
    kind: "refused",
    reason: "This pairing link was used or has expired; run markhor pair again.",
  });
});
