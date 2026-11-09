import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { openChatInPage } from "./page-actions.ts";

describe("openChatInPage", () => {
  it("rejects and disconnects the observer when never ready", async () => {
    let disconnected = 0;

    class FakeObserver {
      observe(): void {}
      disconnect(): void {
        disconnected += 1;
      }
    }

    Object.assign(globalThis, {
      document: { querySelector: () => null, body: {} },
      MutationObserver: FakeObserver,
    });

    await assert.rejects(
      openChatInPage({ conversationId: "c1", click: false, timeoutMs: 20 }),
      /not ready/,
    );
    assert.equal(disconnected, 1);
  });
});
