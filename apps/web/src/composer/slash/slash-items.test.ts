import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCommand } from "../../contract/agent/agent-commands-contract.ts";
import { slashItems } from "./slash-items.ts";

const command = (name: string, description: string | null = null): AgentCommand => ({
  name,
  description,
  kind: "command",
});
const skill = (name: string): AgentCommand => ({ name, description: null, kind: "skill" });

const names = (agent: AgentCommand[], query: string, atStart = true): string[] =>
  slashItems(agent, query, atStart).map((item) => item.name);

test("an agent with no list shows only markhor commands", () => {
  assert.deepEqual(names([], ""), ["model", "stash"]);
});

test("a name match outranks a description match", () => {
  const agent = [command("init", "Review setup"), command("review", "Look over the diff")];

  assert.deepEqual(names(agent, "rev"), ["review", "init"]);
});

test("plugin commands match on the part after the colon", () => {
  assert.deepEqual(names([command("acme:deploy")], "deploy"), ["acme:deploy"]);
});

test("mid-message only skills show, never commands or markhor rows", () => {
  const agent = [command("review"), skill("pdf")];

  assert.deepEqual(names(agent, "", false), ["pdf"]);
});

test("a name clash keeps the agent's name and prefixes ours", () => {
  assert.deepEqual(names([command("model")], "model"), ["model", "markhor:model"]);
});

test("a subsequence of a name matches, below a plain substring", () => {
  assert.deepEqual(names([command("review"), command("compact")], "rvw"), ["review"]);
  assert.deepEqual(names([command("rexv"), command("xrev")], "rev"), ["xrev", "rexv"]);
});

test("no match closes the list", () => {
  assert.deepEqual(names([command("review")], "zzz"), []);
});

test("a skill query lists skills only, never commands or markhor rows", () => {
  const agent = [command("review"), skill("pdf"), skill("deck")];

  assert.deepEqual(names(agent, "", false), ["pdf", "deck"]);
});
