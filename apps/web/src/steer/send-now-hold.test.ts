import assert from "node:assert/strict";
import { test } from "node:test";

import { createSendNowHold } from "./send-now-hold.ts";

const ROW = "01920000-0000-7000-8000-00000000a009";

test("an open edit box is kept outside the row and cleared when the box closes", () => {
  const hold = createSendNowHold();

  hold.track(ROW, "tab b");
  assert.deepEqual(hold.read(ROW), { kind: "unsent", text: "tab b" });
  hold.track(ROW, null);
  assert.equal(hold.read(ROW), undefined);
});

test("a refused Send now keeps the submitted text with the server's reason", () => {
  const hold = createSendNowHold();

  hold.track(ROW, "tab b");
  hold.sending(ROW, "tab b");
  hold.settle(ROW, "tab b", { ok: false, message: "Not steered: sent now with different text" });
  assert.deepEqual(hold.read(ROW), {
    kind: "refused",
    text: "tab b",
    message: "Not steered: sent now with different text",
  });
});

test("the row unmounting cannot erase a send in flight or a refusal", () => {
  const hold = createSendNowHold();

  hold.sending(ROW, "tab b");
  hold.track(ROW, null);
  assert.equal(hold.read(ROW)?.kind, "sending");
  hold.settle(ROW, "tab b", { ok: false, message: "no" });
  hold.track(ROW, null);
  assert.equal(hold.read(ROW)?.kind, "refused");
});

test("a send that lands leaves nothing behind, and a dismissed refusal is gone", () => {
  const hold = createSendNowHold();

  hold.sending(ROW, "tab a");
  hold.settle(ROW, "tab a", { ok: true });
  assert.equal(hold.read(ROW), undefined);
  hold.settle(ROW, "tab b", { ok: false, message: "no" });
  hold.dismiss(ROW);
  assert.equal(hold.read(ROW), undefined);
});

test("listeners hear each change, and only until they unsubscribe", () => {
  const hold = createSendNowHold();
  let heard = 0;
  const stop = hold.subscribe(() => {
    heard += 1;
  });

  hold.track(ROW, "a");
  hold.track(ROW, "a");
  hold.track(ROW, "b");
  stop();
  hold.track(ROW, null);
  assert.equal(heard, 2);
});
