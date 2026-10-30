import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { shellPreview } from "./preview-shell.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

function withShell(shell: unknown): void {
  Reflect.set(globalThis, "window", { __markhorShell: shell });
}

test("a browser tab has no preview window to pop out to", () => {
  withShell(undefined);

  assert.equal(shellPreview(), null);
});

test("the app's bridge offers pop out only when it is a function", () => {
  withShell({ preview: { popOut: () => Promise.resolve() } });
  assert.notEqual(shellPreview(), null);

  withShell({ preview: { popOut: "yes" } });
  assert.equal(shellPreview(), null);

  withShell({ speech: {} });
  assert.equal(shellPreview(), null);
});
