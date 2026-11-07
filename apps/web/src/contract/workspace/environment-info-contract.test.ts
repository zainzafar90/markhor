import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readEnvironmentInfo } from "./environment-info-contract.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function fixture(file: string): Record<string, unknown> {
  return JSON.parse(readFileSync(new URL(file, FIXTURES), "utf8")) as Record<string, unknown>;
}

test("the machine name is read when the server sends one", () => {
  assert.equal(readEnvironmentInfo(fixture("environment.json")).machine_name, "Zains-MacBook-Pro");
});

test("an older server without the name still parses", () => {
  const { machine_name: _dropped, ...older } = fixture("environment.json");
  const info = readEnvironmentInfo(older);

  assert.equal("machine_name" in info, false);
  assert.equal("machine_name" in readEnvironmentInfo(fixture("environment-acp.json")), false);
});

test("the server's home is read when sent and optional when not", () => {
  assert.equal(readEnvironmentInfo(fixture("environment.json")).home_dir, "/Users/zainzafar");
  assert.equal("home_dir" in readEnvironmentInfo(fixture("environment-acp.json")), false);
  assert.equal(
    parseWith(readEnvironmentInfo, { ...fixture("environment.json"), home_dir: 4 }).ok,
    false,
  );
});

test("a machine name must be a string", () => {
  const bad = { ...fixture("environment.json"), machine_name: 4 };

  assert.equal(parseWith(readEnvironmentInfo, bad).ok, false);
});
