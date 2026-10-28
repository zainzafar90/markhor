import assert from "node:assert/strict";
import { test } from "node:test";

import { readOtherServerLink } from "./other-server-link.ts";

const HERE = "https://box.ts.net";

test("a pairing link for another server gives its host and the whole link", () => {
  const link = "https://other.ts.net/#pair=c0de";

  assert.deepEqual(readOtherServerLink(` ${link}\n`, HERE), { link, host: "other.ts.net" });
});

test("a token link on another port keeps the port in the host", () => {
  const link = "http://100.88.140.26:7420/#token=zenro_x";

  assert.deepEqual(readOtherServerLink(link, HERE), { link, host: "100.88.140.26:7420" });
});

test("a link for this server is not another server's", () => {
  assert.equal(readOtherServerLink(`${HERE}/#pair=c0de`, HERE), null);
});

test("another server's link with no code or token offers nothing to pair with", () => {
  assert.equal(readOtherServerLink("https://other.ts.net/", HERE), null);
});

test("a raw token and broken text are not links to another server", () => {
  assert.equal(readOtherServerLink("zenro_x", HERE), null);
  assert.equal(readOtherServerLink("https://", HERE), null);
});
