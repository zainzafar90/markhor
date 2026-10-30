import assert from "node:assert/strict";
import { test } from "node:test";

import { retryFailedId } from "./resend-retry-id.ts";

/* vectors asserted by command-derived-id.rs and command-send-again-retry.rs */
test("the derived id matches the server's known answer", async () => {
  const derived = await retryFailedId("01890a5d-ac96-774b-bcce-b302099a8057");

  assert.equal(derived, "638368b8-c50e-80b2-a83d-e30c7bf5a7ab");
});

test("it is version 8, stable, and different per original", async () => {
  const one = await retryFailedId("01890a5d-ac96-774b-bcce-b302099a8057");
  const other = await retryFailedId("01890a5d-ac96-774b-bcce-b302099a8058");

  assert.equal(one[14], "8");
  assert.notEqual(one, other);
  assert.equal(await retryFailedId("01890a5d-ac96-774b-bcce-b302099a8057"), one);
});

test("a value that is not a uuid is refused", async () => {
  await assert.rejects(retryFailedId("nope"));
});
