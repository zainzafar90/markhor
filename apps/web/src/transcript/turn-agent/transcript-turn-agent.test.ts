import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { turnAgent } from "./transcript-turn-agent.ts";

function user(id: string, ran_by?: { harness: "claude" | "acp"; acp_agent?: string }): Block {
  return {
    ...(ran_by === undefined ? {} : { ran_by }),
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "user_text",
    status: "completed",
    text: "hello",
    recovery: null,
  };
}

function switched(id: string, agent: "claude" | "codex"): Block {
  return {
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "agent_switch",
    agent,
    model: "m",
    switch_kind: "switched",
    brief_tokens: null,
    brief_blob_id: null,
  };
}

function lookup(...blocks: Block[]): (id: string) => Block | undefined {
  return (id) => blocks.find((block) => block.block_id === id);
}

const blocks = [
  user("u1"),
  switched("s1", "codex"),
  user("u2"),
  switched("s2", "claude"),
  user("u3"),
];
const order = blocks.map((block) => block.block_id);
const get = lookup(...blocks);

test("a chat that never switched shows no badge", () => {
  assert.equal(turnAgent(["u1", "u2"], lookup(user("u1"), user("u2")), "u2"), null);
});

test("a turn before the first switch has no known agent", () => {
  assert.equal(turnAgent(order, get, "u1"), null);
});

test("a turn after a switch is badged with the new agent", () => {
  assert.deepEqual(turnAgent(order, get, "u2"), { harness: "codex", model: "m" });
});

test("a switch back badges the original agent again", () => {
  assert.deepEqual(turnAgent(order, get, "u3"), { harness: "claude", model: "m" });
});

test("a turn that carries its run.started agent is badged before any switch", () => {
  const ran: Block = user("u1", { harness: "acp", acp_agent: "hermes" });

  assert.deepEqual(turnAgent(["u1"], lookup(ran), "u1"), { harness: "acp", acp_agent: "hermes" });
});

test("the run.started agent wins over the switch derivation", () => {
  const ran: Block = user("u2", { harness: "claude" });
  const list = [switched("s1", "codex"), ran];
  const ids = list.map((block) => block.block_id);

  assert.deepEqual(turnAgent(ids, lookup(...list), "u2"), { harness: "claude" });
});

test("a rewound switch does not badge later turns", () => {
  const rewound: Block = { ...switched("s1", "codex"), rewound: "r1" };
  const list = [user("u1"), rewound, user("u2")];
  const ids = list.map((block) => block.block_id);

  assert.equal(turnAgent(ids, lookup(...list), "u2"), null);
});
