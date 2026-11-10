import assert from "node:assert/strict";
import test from "node:test";

import { actionById, slotAction } from "../../shortcuts/shortcut-actions.ts";
import { scriptActionId, scriptNameOf } from "./shortcut-script-action.ts";
import { loadBindings, saveBinding } from "../../shortcuts/shortcut-store.ts";

const env = { platform: "mac", desktopApp: false } as const;

function memory(): Pick<Storage, "getItem" | "setItem" | "removeItem"> {
  const data = new Map<string, string>();

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

test("script ids round-trip names with odd characters", () => {
  for (const name of ["build", "a#2", "run all", "é/x"]) {
    assert.equal(scriptNameOf(scriptActionId(name)), name);
  }

  assert.equal(scriptNameOf("chat.new"), null);
  assert.equal(slotAction(scriptActionId("a#2"))?.id, scriptActionId("a#2"));
  assert.equal(actionById("script."), undefined);
});

test("a script key saves, survives reload and collides like others", () => {
  const storage = memory();
  const id = scriptActionId("build");

  assert.deepEqual(saveBinding(storage, id, "Mod+Alt+B", env), { ok: true });
  assert.equal(loadBindings(storage, env).problems.length, 0);
  assert.ok(loadBindings(storage, env).bindings.get(id));

  const clash = saveBinding(storage, scriptActionId("test"), "Mod+Alt+B", env);

  assert.equal(clash.ok, false);
});
