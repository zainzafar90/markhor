import assert from "node:assert/strict";
import { test } from "node:test";

import { waitForTerminalFont } from "./terminal-font.ts";

test("terminal font waits for Plex Mono before measuring", async () => {
  let ready = false;
  let requested = "";
  const loaded = Promise.withResolvers<FontFace[]>();
  const waiting = waitForTerminalFont(
    {
      load: (font) => {
        requested = font;
        return loaded.promise;
      },
    },
    '14px "IBM Plex Mono", monospace',
  ).then(() => {
    ready = true;
  });

  await Promise.resolve();
  assert.equal(ready, false);
  assert.equal(requested, '14px "IBM Plex Mono", monospace');
  loaded.resolve([]);
  await waiting;
  assert.equal(ready, true);
});

test("terminal font proceeds after 1500 ms even if the font never loads", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  let ready = false;
  const waiting = waitForTerminalFont({ load: () => new Promise(() => {}) }, "14px monospace").then(
    () => {
      ready = true;
    },
  );

  context.mock.timers.tick(1499);
  await Promise.resolve();
  assert.equal(ready, false);
  context.mock.timers.tick(1);
  await waiting;
  assert.equal(ready, true);
});

test("terminal font load failures still allow a usable terminal", async () => {
  await waitForTerminalFont(
    {
      load: async () => {
        throw new Error("font unavailable");
      },
    },
    "14px monospace",
  );
});
