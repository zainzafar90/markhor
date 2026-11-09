import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { openEditorUrl } from "./editor-bridge.ts";

afterEach(() => Reflect.deleteProperty(globalThis, "window"));

test("the desktop app gets the url and root, never a navigation", () => {
  const calls: string[][] = [];
  const navigated: string[] = [];

  Reflect.set(globalThis, "window", {
    __markhorShell: {
      editor: {
        open: (url: string, root: string) => {
          calls.push([url, root]);

          return Promise.resolve();
        },
      },
    },
  });
  openEditorUrl("vscode://file/a/b.ts", "/a", (url) => navigated.push(url));

  assert.deepEqual(calls, [["vscode://file/a/b.ts", "/a"]]);
  assert.deepEqual(navigated, []);
});

test("a browser navigates to the editor url", () => {
  const navigated: string[] = [];

  Reflect.set(globalThis, "window", {});
  openEditorUrl("vscode://file/a/b.ts", "/a", (url) => navigated.push(url));

  assert.deepEqual(navigated, ["vscode://file/a/b.ts"]);
});
