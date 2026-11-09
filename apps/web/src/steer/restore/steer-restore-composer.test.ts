import assert from "node:assert/strict";
import { test } from "node:test";

import type { ComposerText } from "../../composer/use-composer-text.ts";

/* the tray module listens on window at load */
Object.defineProperty(globalThis, "window", { value: { addEventListener: () => undefined } });

const { writeDraft } = await import("../../composer/composer-draft.ts");
const { restoreIntoComposer } = await import("./steer-restore-composer.ts");

function memoryLocks(): Pick<LockManager, "request"> {
  let tail: Promise<unknown> = Promise.resolve();

  return {
    request: ((_name: string, work: () => unknown) => {
      const run = tail.then(() => work());

      tail = run.catch(() => undefined);

      return run;
    }) as LockManager["request"],
  };
}

function install(onFirstSet: () => void): Map<string, string> {
  const items = new Map<string, string>();
  let armed = true;

  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: {
      getItem: (key: string) => items.get(key) ?? null,
      removeItem: (key: string) => void items.delete(key),
      setItem: (key: string, value: string) => {
        if (armed) {
          armed = false;
          onFirstSet();
        }

        items.set(key, value);
      },
    },
  });
  Object.defineProperty(globalThis.navigator, "locks", {
    configurable: true,
    value: memoryLocks(),
  });

  return items;
}

test("another tab saving mid-restore is not overwritten by the restore", async () => {
  const items = install(() => writeDraft("c1", "typed in tab b"));
  const shown: string[] = [];
  const draft = {
    read: () => "",
    restoreText: (t: string) => {
      shown.push(t);
      writeDraft("c1", t);
    },
    showSaved: (t: string) => shown.push(t),
  } as unknown as ComposerText;

  await restoreIntoComposer(draft, "c1", "steer");
  await new Promise((done) => setTimeout(done, 0));

  assert.deepEqual(shown, ["steer"]);
  assert.equal(items.get("markhor.draft:c1"), "typed in tab b");
});
