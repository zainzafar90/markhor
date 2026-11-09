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

test("each ACP agent carries its own capabilities", () => {
  const [agent] = readEnvironmentInfo(fixture("environment-acp.json")).acp_agents;

  assert.deepEqual(agent?.capabilities, { steer: false, fork: false, model_in_place: true });
});

test("each ACP agent carries its last-launch status", () => {
  const [hermes, grok, devin] = readEnvironmentInfo(fixture("environment-acp.json")).acp_agents;

  assert.deepEqual(hermes?.status, { reach: "reachable", version: "0.4.2" });
  assert.equal(grok?.status?.failure, "the agent exited during initialize");
  assert.deepEqual(devin?.status, { reach: "untried" });
});

test("an older server without agent status still parses", () => {
  const legacy = fixture("legacy/environment-before-acp-status.json");
  const [agent] = readEnvironmentInfo(legacy).acp_agents;

  assert.equal(agent !== undefined && "status" in agent, false);
});

test("an unknown reach value is refused", () => {
  const bad = fixture("environment-acp.json");

  bad["acp_agents"] = [{ id: "hermes", label: "Hermes", status: { reach: "maybe" } }];

  assert.equal(parseWith(readEnvironmentInfo, bad).ok, false);
});

test("an older server without agent capabilities still parses", () => {
  const legacy = fixture("legacy/environment-before-acp-capabilities.json");
  const [agent] = readEnvironmentInfo(legacy).acp_agents;

  assert.equal(agent !== undefined && "capabilities" in agent, false);
});

test("an agent capability must be a boolean", () => {
  const bad = fixture("environment-acp.json");
  const caps = { steer: 1, fork: false, model_in_place: true };

  bad["acp_agents"] = [{ id: "hermes", label: "Hermes", capabilities: caps }];

  assert.equal(parseWith(readEnvironmentInfo, bad).ok, false);
});

test("a machine name must be a string", () => {
  const bad = { ...fixture("environment.json"), machine_name: 4 };

  assert.equal(parseWith(readEnvironmentInfo, bad).ok, false);
});
