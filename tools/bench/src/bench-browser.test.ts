import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";

import type { Browser } from "playwright";

import { openClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";

const listeners = (): number =>
  process.getActiveResourcesInfo().filter((name) => name === "TCPServerWrap").length;

const server: MarkhorServer = {
  origin: "http://127.0.0.1:9",
  token: "t",
  pid: 0,
  stop: async () => {},
};

function failingBrowser(contextClose: () => Promise<void>): Browser {
  const context = {
    addInitScript: async () => {},
    newPage: async () => {
      throw new Error("no page");
    },
    close: contextClose,
  };

  return {
    browserType: () => ({ name: () => "chromium" }),
    newContext: async () => context,
  } as unknown as Browser;
}

describe("openClient", () => {
  it("closes the proxy when setup fails", async () => {
    const before = listeners();

    await assert.rejects(
      openClient(
        failingBrowser(async () => {}),
        server,
        null,
      ),
      /no page/,
    );
    await sleep(20);
    assert.equal(listeners(), before);
  });

  it("closes the proxy when closing the context also fails", async () => {
    const before = listeners();

    await assert.rejects(
      openClient(
        failingBrowser(async () => {
          throw new Error("close failed");
        }),
        server,
        null,
      ),
      /no page/,
    );
    await sleep(20);
    assert.equal(listeners(), before);
  });
});
