import assert from "node:assert/strict";
import { test } from "node:test";

import { cacheFor, fakePort, page, withGeneration } from "./snapshot-test-kit.ts";

test("saving, retaining and clearing for one server leave another server's snapshots", async () => {
  const port = fakePort();
  const mac = cacheFor(port, { value: "mac-token" }, "https://mac:7420");
  const vps = cacheFor(port, { value: "vps-token" }, "https://vps:7420");

  await vps.save("vps-chat", withGeneration(9));
  await mac.save("mac-chat", withGeneration(1));
  await mac.retain(page.environment_id, 1);
  assert.deepEqual(await vps.read("vps-chat"), withGeneration(9));

  for (let index = 1; index <= 7; index += 1) {
    await mac.save(`more-${index}`, page);
  }

  await mac.clear();
  assert.deepEqual(await vps.read("vps-chat"), withGeneration(9));
  assert.equal(port.pages.size, 1);
});

test("a closed cache waits for queued writes, then ignores new ones", async () => {
  const port = fakePort();
  const write = port.write;
  const gate = Promise.withResolvers<void>();

  port.write = async (entry, value) => {
    await gate.promise;
    await write(entry, value);
  };

  const cache = cacheFor(port, { value: "token" });
  const pending = cache.save("chat-1", page);
  let closed = false;
  const closing = cache.close().then(() => (closed = true));

  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.equal(closed, false);
  gate.resolve();
  await closing;
  await pending;
  assert.equal(port.pages.size, 1);

  await cache.save("chat-2", page);
  await cache.retain(page.environment_id, 99);
  assert.equal(port.pages.size, 1);
});
