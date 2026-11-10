import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../../shortcuts/shortcut-actions.ts";
import { composerKeyDown, type KeyDeps } from "../composer-keydown.ts";

function enterWith(sendKey: KeyDeps["sendKey"]): boolean[] {
  const sent: boolean[] = [];
  const deps = {
    bindings: defaultBindings("mac"),
    sendKey,
    menu: { open: false, visible: false },
    running: false,
    send: (other: boolean) => sent.push(other),
  } as unknown as KeyDeps;
  const event = {
    key: "Enter",
    shiftKey: false,
    altKey: false,
    ctrlKey: false,
    metaKey: false,
    keyCode: 13,
    defaultPrevented: false,
    nativeEvent: { isComposing: false },
    currentTarget: {},
    preventDefault() {},
  };

  composerKeyDown(deps)(event as never);

  return sent;
}

test("the handler follows the send key it is given", () => {
  assert.deepEqual(enterWith("enter"), [false]);
  assert.deepEqual(enterWith("mod-enter"), []);
});
