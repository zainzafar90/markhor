import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "../mock/mock-api.ts";
import { ageText, lastSeenText, pairedText } from "./device-format.ts";
import { countdownText, secondsLeft } from "./pairing-countdown.ts";
import { buildPairingUrl } from "./pairing-link-url.ts";

test("a time is told in the largest unit that fits", () => {
  assert.equal(ageText(59), "just now");
  assert.equal(ageText(60), "1 min ago");
  assert.equal(ageText(3_599), "59 min ago");
  assert.equal(ageText(3_600), "1 h ago");
  assert.equal(ageText(86_400 * 3), "3 d ago");
});

test("never seen reads as such and a recent request reads as active", () => {
  assert.equal(lastSeenText(null, 1_000), "Not seen yet");
  assert.equal(lastSeenText(990, 1_000), "Active now");
  assert.equal(lastSeenText(1_000 - 600, 1_000), "Seen 10 min ago");
  assert.equal(lastSeenText(2_000, 1_000), "Active now");
  assert.equal(pairedText(1_000 - 86_400, 1_000), "Paired 1 d ago");
});

test("the countdown shows minutes and seconds and stops at expired", () => {
  assert.equal(secondsLeft(1_600, 1_000_000), 600);
  assert.equal(secondsLeft(1_600, 1_599_400), 1);
  assert.equal(secondsLeft(1_600, 1_700_000), 0);
  assert.equal(countdownText(600), "10:00");
  assert.equal(countdownText(65), "1:05");
  assert.equal(countdownText(0), "Expired");
});

test("the link keeps the code in the fragment and the origin only", () => {
  const built = buildPairingUrl("https://markhor.tailde7922.ts.net/some/path?x=1 ", "abc123");

  assert.deepEqual(built, {
    kind: "ok",
    url: "https://markhor.tailde7922.ts.net/#pair=abc123",
    loopback: false,
  });
});

test("a loopback address is flagged because a phone cannot reach it", () => {
  for (const host of ["http://127.0.0.1:7420", "http://localhost:7420", "http://[::1]:7420"]) {
    const built = buildPairingUrl(host, "c");

    assert.equal(built.kind === "ok" && built.loopback, true, host);
  }
});

test("an address that is not http or https is refused", () => {
  for (const text of ["", "markhor", "ftp://host", "javascript:alert(1)"]) {
    assert.equal(buildPairingUrl(text, "c").kind, "invalid", text);
  }
});

test("a device paired by link cannot change the list, rename, switch, revoke or mint a link", async () => {
  const guest = createMockApi({ stepDelayMs: 0, harnesses: ["claude"], devices: { owner: false } });
  const list = await guest.getDevices();

  assert.equal(list.kind === "ok" && list.value.can_manage, false);

  const attempts = [
    guest.renameDevice("0f1e2d3c4b5a", { name: "x" }),
    guest.switchDeviceTerminal("0f1e2d3c4b5a", { enabled: true }),
    guest.switchDeviceHub("0f1e2d3c4b5a", { enabled: true }),
    guest.revokeDevice("0f1e2d3c4b5a", { confirm_self: false }),
    guest.createPairingLink({ name: "new" }),
  ];

  for (const result of await Promise.all(attempts)) {
    assert.equal(result.kind === "rejected" && result.error.error, "owner_only");
  }
});

test("the owner mock asks for confirm to revoke itself and keeps the last owner", async () => {
  const owner = createMockApi({ stepDelayMs: 0, harnesses: ["claude"] });
  const self = "a1b2c3d4e5f6";
  const plain = await owner.revokeDevice(self, { confirm_self: false });

  assert.equal(plain.kind === "rejected" && plain.error.error, "confirm_required");

  const other = await owner.revokeDevice("0f1e2d3c4b5a", { confirm_self: false });

  assert.equal(other.kind, "ok");

  const last = await owner.revokeDevice(self, { confirm_self: true });

  assert.equal(last.kind === "rejected" && last.error.error, "last_owner");
});

test("the owner mock limits pairing links to a burst of five", async () => {
  const owner = createMockApi({ stepDelayMs: 0, harnesses: ["claude"] });

  for (let count = 0; count < 5; count += 1) {
    assert.equal((await owner.createPairingLink({ name: "new" })).kind, "ok");
  }

  const sixth = await owner.createPairingLink({ name: "new" });

  assert.equal(sixth.kind === "rejected" && sixth.error.error, "rate_limited");
});
