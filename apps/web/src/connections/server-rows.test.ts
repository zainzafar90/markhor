import assert from "node:assert/strict";
import { test } from "node:test";

import type { EnvironmentRef } from "../app/app-session.ts";
import { buildServerRows, canManage } from "./server-rows.ts";

const HERE = "https://vps.tail.ts.net";
const SELF: EnvironmentRef = { key: HERE, label: "vps", current: true, machine: { kind: "local" } };
const PEER: EnvironmentRef = {
  key: `${HERE}/v1/peers/studio`,
  label: "studio",
  current: false,
  machine: { kind: "peer", peer_id: "studio" },
};
const MAC_REF: EnvironmentRef = { key: "http://mac:7420", label: "Studio Mac", current: false };
const MAC = { url: "http://mac:7420", token: "t", name: "Studio Mac" };
const NAS = { url: "http://100.64.0.9:7420", token: "n", off: true };

function rows() {
  return buildServerRows(
    [{ environment: SELF }, { environment: PEER }, { environment: MAC_REF }],
    [MAC, NAS],
    HERE,
  );
}

function manageable(address: string): boolean {
  const row = rows().find((each) => each.address === address);

  assert.ok(row);
  return canManage(row);
}

test("every live session is listed with the scheme and port it was reached by", () => {
  const found = rows();

  assert.deepEqual(
    found.map((row) => [row.name, row.address, row.kind]),
    [
      ["vps", HERE, "current"],
      ["studio", PEER.key, "peer"],
      ["Studio Mac", "http://mac:7420", "paired"],
      ["100.64.0.9", "http://100.64.0.9:7420", "paired"],
    ],
  );
});

test("a switched-off server has no session but is still listed, marked off", () => {
  const off = rows().find((row) => row.address === NAS.url);

  assert.equal(off?.off, true);
  assert.equal(rows().filter((row) => row.off).length, 1);
});

test("only a paired server can be renamed, switched off or removed", () => {
  assert.equal(manageable(HERE), false);
  assert.equal(manageable(PEER.key), false);
  assert.equal(manageable(MAC.url), true);
  assert.equal(manageable(NAS.url), true);
});

test("a pairing for the page's own address is folded into the current server", () => {
  const same = buildServerRows([{ environment: SELF }], [{ url: HERE, token: "x" }], HERE);

  assert.deepEqual(
    same.map((row) => row.kind),
    ["current"],
  );
});
