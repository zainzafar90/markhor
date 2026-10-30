import assert from "node:assert/strict";
import { test } from "node:test";

import { retryFailedId } from "./resend-retry-id.ts";

/* vectors asserted by command-derived-id.rs and command-send-again-retry.rs */
test("the derived id matches the server's known answer", () => {
  const derived = retryFailedId("01890a5d-ac96-774b-bcce-b302099a8057");

  assert.equal(derived, "638368b8-c50e-80b2-a83d-e30c7bf5a7ab");
});

test("it is version 8, stable, and different per original", () => {
  const one = retryFailedId("01890a5d-ac96-774b-bcce-b302099a8057");
  const other = retryFailedId("01890a5d-ac96-774b-bcce-b302099a8058");

  assert.equal(one[14], "8");
  assert.notEqual(one, other);
  assert.equal(retryFailedId("01890a5d-ac96-774b-bcce-b302099a8057"), one);
});

test("a value that is not a uuid is refused", () => {
  assert.throws(() => retryFailedId("nope"));
});

test("it needs no SubtleCrypto, as on a plain http page", () => {
  const proto = Object.getPrototypeOf(crypto);
  const real = Object.getOwnPropertyDescriptor(proto, "subtle");

  Object.defineProperty(proto, "subtle", { configurable: true, get: () => undefined });

  try {
    assert.equal(
      retryFailedId("01890a5d-ac96-774b-bcce-b302099a8057"),
      "638368b8-c50e-80b2-a83d-e30c7bf5a7ab",
    );
  } finally {
    if (real) {
      Object.defineProperty(proto, "subtle", real);
    }
  }
});
