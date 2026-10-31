import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { createActivityIndex } from "./activity-index.ts";

function tool(run: string, n: number, command: string, isError: boolean | null = null): Block {
  return {
    block_id: `tool:${run}:${n}`,
    ordinal: n,
    command_id: null,
    run_id: run,
    kind: "tool",
    tool_id: `t${n}`,
    name: "Bash",
    input_preview: `{"command":"${command}"}`,
    input_blob_id: null,
    is_error: isError,
    output_preview: null,
    blob_id: null,
  };
}

function thought(run: string, n: number, text: string): Block {
  return {
    block_id: `rsn:${run}:${n}`,
    ordinal: n,
    command_id: null,
    run_id: run,
    kind: "reasoning",
    text,
  };
}

function reply(run: string, n: number, text: string): Block {
  return {
    block_id: `txt:${run}:${n}`,
    ordinal: n,
    command_id: null,
    run_id: run,
    kind: "assistant_text",
    text,
  };
}

test("a running tool is the label until its result lands", () => {
  const index = createActivityIndex();

  index.remember(tool("a", 1, "ls"));
  assert.equal(index.read("a").label, "Running `ls`");

  index.remember(tool("a", 1, "ls", false));
  assert.equal(index.read("a").label, "Working");
});

test("thought text moves the label as it streams", () => {
  const index = createActivityIndex();

  index.remember(thought("a", 1, "Checking the first file."));
  assert.equal(index.read("a").label, "Checking the first file.");

  index.remember(thought("a", 1, "Checking the first file.\n\n**Now the second**"));
  assert.equal(index.read("a").label, "Now the second");
});

test("a reply after thinking says the reply is being written", () => {
  const index = createActivityIndex();

  index.remember(thought("a", 1, "hmm"));
  index.remember(reply("a", 2, "Here"));
  assert.equal(index.read("a").label, "Writing the reply");
});

test("another run id reads as idle so the tail never shows stale work", () => {
  const index = createActivityIndex();

  index.remember(tool("a", 1, "ls"));
  assert.equal(index.read("b").label, "Working");
  assert.deepEqual(index.read("b").items, []);
  assert.equal(index.read(null).label, "Working");
});

test("a newer run replaces the old run's activity", () => {
  const index = createActivityIndex();

  index.remember(tool("a", 1, "old"));
  index.remember(tool("b", 5, "new"));
  assert.equal(index.read("b").label, "Running `new`");
  assert.equal(index.read("b").items.length, 1);
});

test("older pages of an earlier run do not take over the label", () => {
  const index = createActivityIndex();

  index.remember(tool("b", 5, "new"));
  index.remember(tool("a", 1, "old"));
  assert.equal(index.read("b").label, "Running `new`");
});

test("pages arriving newest first still end on the newest run", () => {
  const index = createActivityIndex();

  index.remember(thought("b", 9, "Fresh thought."));
  index.remember(tool("b", 8, "ls", false));
  index.remember(tool("a", 3, "old"));
  assert.equal(index.read("b").label, "Fresh thought.");
  assert.equal(index.read("b").items.length, 2);
});

test("items keep only the last five, oldest first", () => {
  const index = createActivityIndex();

  for (let n = 1; n <= 8; n += 1) {
    index.remember(tool("a", n, `cmd${n}`, false));
  }

  const texts = index.read("a").items.map((item) => item.text);

  assert.deepEqual(
    texts,
    [4, 5, 6, 7, 8].map((n) => `Running \`cmd${n}\``),
  );
});

test("items mark running, done and failed tools", () => {
  const index = createActivityIndex();

  index.remember(tool("a", 1, "one", false));
  index.remember(tool("a", 2, "two", true));
  index.remember(tool("a", 3, "three"));

  assert.deepEqual(
    index.read("a").items.map((item) => item.state),
    ["done", "failed", "running"],
  );
});

test("a thought is running only while it is the newest block", () => {
  const index = createActivityIndex();

  index.remember(thought("a", 1, "**Plan**"));
  assert.equal(index.read("a").items[0]?.state, "running");

  index.remember(tool("a", 2, "ls", false));
  assert.equal(index.read("a").items[0]?.state, "done");
});

test("the thought tail shows the last lines only while thinking", () => {
  const index = createActivityIndex();
  const lines = Array.from({ length: 9 }, (_, n) => `line ${n + 1}`).join("\n");

  index.remember(thought("a", 1, lines));
  assert.deepEqual(index.read("a").thought.length, 6);
  assert.equal(index.read("a").thought.at(-1), "line 9");

  index.remember(reply("a", 2, "done"));
  assert.deepEqual(index.read("a").thought, []);
});

test("parallel tools list the newest as the label with a count", () => {
  const index = createActivityIndex();

  index.remember(tool("a", 1, "one"));
  index.remember(tool("a", 2, "two"));
  assert.equal(index.read("a").label, "Running `two` and 1 more");
});

test("blocks that are not activity leave the view untouched", () => {
  const index = createActivityIndex();

  index.remember(tool("a", 1, "ls"));

  const before = index.read("a");

  index.remember({
    block_id: "cmd:x",
    ordinal: 9,
    command_id: "x",
    run_id: null,
    kind: "user_text",
    text: "hi",
    status: "running",
    recovery: null,
  });
  assert.equal(index.read("a"), before);
});

test("clear forgets everything", () => {
  const index = createActivityIndex();

  index.remember(tool("a", 1, "ls"));
  index.clear();
  assert.equal(index.read("a").label, "Working");
});
