import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { canOpenFolder, openFolder } from "./worktree-folder.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

test("browsers cannot open a folder", () => {
  Reflect.set(globalThis, "window", {});
  assert.equal(canOpenFolder(), false);
  assert.doesNotThrow(() => openFolder("/work/a"));
});

test("the desktop app is asked to reveal the path", () => {
  const paths: string[] = [];

  Reflect.set(globalThis, "window", {
    __markhorShell: {
      folder: {
        reveal: (path: string) => {
          paths.push(path);
          return Promise.resolve();
        },
      },
    },
  });
  assert.equal(canOpenFolder(), true);
  openFolder("/work/a");
  assert.deepEqual(paths, ["/work/a"]);
});

test("a refused reveal does not become an unhandled rejection", async () => {
  const seen: unknown[] = [];
  const onRejection = (reason: unknown) => seen.push(reason);

  process.on("unhandledRejection", onRejection);
  Reflect.set(globalThis, "window", {
    __markhorShell: { folder: { reveal: () => Promise.reject(new Error("remote server")) } },
  });
  openFolder("/work/a");
  await new Promise((resolve) => setTimeout(resolve, 10));
  process.off("unhandledRejection", onRejection);
  assert.deepEqual(seen, []);
});
