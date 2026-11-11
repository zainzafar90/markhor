import assert from "node:assert/strict";
import { test } from "node:test";

import { initializeDesktopToken, readStoredToken } from "../auth/auth-token.ts";
import { memoryStorage } from "../send/send-record.ts";
import { dropRefusedToken } from "./refused-token.ts";

test("a refused token that another window replaced reconnects the session", async () => {
  let item: string | null = "fake-old";
  const calls: string[] = [];
  const session = {
    outbox: { resumeUnauthorized: () => calls.push("resume") },
    sync: { connect: async () => void calls.push("connect") },
  };

  Reflect.set(globalThis, "localStorage", memoryStorage());
  Reflect.set(globalThis, "window", {
    __markhorShell: {
      mac: true,
      token: {
        read: async () => item,
        save: async (token: string | null) => {
          item = token;
        },
      },
    },
  });

  await initializeDesktopToken();
  item = "fake-newer";
  await dropRefusedToken((state) => calls.push(state.kind), session);

  assert.equal(readStoredToken(), "fake-newer");
  assert.deepEqual(calls, ["resume", "connect"]);
});
