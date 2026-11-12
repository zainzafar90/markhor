import assert from "node:assert/strict";
import test from "node:test";

import { linuxFootprint, webContentCommand, webkitHelperCommand } from "./bench-webkit-process.ts";

test("WebKit helper discovery matches the GPU and network processes", () => {
  const gpu = ` 40 /tmp/pw/webkit-1/com.apple.WebKit.GPU.xpc/Contents/MacOS/com.apple.WebKit.GPU`;
  const content = " 38 /tmp/pw/webkit-1/com.apple.WebKit.WebContent.xpc/Contents/MacOS/x";

  assert.equal(webkitHelperCommand(gpu, "/tmp/pw/webkit-1"), true);
  assert.equal(webkitHelperCommand(gpu, "/other"), false);
  assert.equal(webkitHelperCommand(content, "/tmp/pw/webkit-1"), false);
});

const HOME = "/tmp/playwright/webkit-2370";

test("WebKit discovery recognizes Linux's content process only", () => {
  assert.equal(webContentCommand(` 38 ${HOME}/minibrowser-wpe/bin/WPEWebProcess 4 16`, HOME), true);
  assert.equal(
    webContentCommand(` 36 ${HOME}/minibrowser-wpe/bin/WPENetworkProcess 2 12`, HOME),
    false,
  );
  assert.equal(
    webContentCommand(` 5 node -e ${HOME}/minibrowser-wpe/bin/WPEWebProcess`, HOME),
    false,
  );
  assert.equal(webContentCommand(" 38 /another/webkit/WPEWebProcess 4 16", HOME), false);
});

test("WebKit discovery preserves the macOS content process", () => {
  assert.equal(
    webContentCommand(
      ` 38 ${HOME}/com.apple.WebKit.WebContent.xpc/Contents/MacOS/com.apple.WebKit.WebContent`,
      HOME,
    ),
    true,
  );
});

test("Linux footprint includes proportional resident and swapped pages", () => {
  assert.equal(linuxFootprint("Rss: 900 kB\nPss: 123 kB\nSwapPss: 4 kB\n"), 127 * 1024);
  assert.throws(() => linuxFootprint("Rss: 900 kB\n"), /Pss/);
  assert.throws(() => linuxFootprint("Pss: 0 kB\nSwapPss: 0 kB\n"), /positive/);
});
