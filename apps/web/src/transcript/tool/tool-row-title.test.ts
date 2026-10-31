import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { toolRowTitle } from "./tool-row-title.ts";

type Tool = Extract<Block, { kind: "tool" }>;

function tool(name: string, input: string, isError: boolean | null): Tool {
  return {
    block_id: "tool:r:1",
    ordinal: 1,
    command_id: null,
    run_id: "r",
    kind: "tool",
    tool_id: "t1",
    name,
    input_preview: input,
    input_blob_id: null,
    is_error: isError,
    output_preview: null,
    blob_id: null,
  };
}

const FINISHED: readonly [string, string, string][] = [
  ["Bash", '{"command":"pnpm test"}', "Ran `pnpm test`"],
  ["bash", '{"command":"ls -la"}', "Ran `ls -la`"],
  ["commandExecution", '{"command":"/bin/bash -lc \\"pnpm test\\"","cwd":"/w"}', "Ran `pnpm test`"],
  ["commandExecution", '{"command":"/bin/zsh -lc \'git status\'"}', "Ran `git status`"],
  ["exec_command", '{"command":"make"}', "Ran `make`"],
  ["Read", '{"file_path":"src/a.ts"}', "Read src/a.ts"],
  ["read", '{"path":"src/a.ts"}', "Read src/a.ts"],
  ["Edit", '{"file_path":"src/a.ts"}', "Edited src/a.ts"],
  ["Write", '{"file_path":"src/a.ts"}', "Edited src/a.ts"],
  ["fileChange", '{"changes":[{"kind":"add","path":"a.rs"}]}', "Edited a.rs"],
  ["Glob", '{"pattern":"src/*.ts"}', "Searched for `src/*.ts`"],
  ["Grep", '{"pattern":"foo"}', "Searched for `foo`"],
  ["webSearch", '{"query":"rust async"}', "Searched for `rust async`"],
  ["search", '{"query":"auth flow"}', "Searched for `auth flow`"],
  ["WebFetch", '{"url":"https://example.com/docs"}', "Fetched example.com"],
  ["TodoWrite", '{"todos":[]}', "Updated the to-do list"],
  ["Task", '{"description":"Find callers"}', "Ran a sub-agent: Find callers"],
  ["mcpToolCall", '{"server":"db","tool":"query"}', "Used query"],
  ["Bash", "{}", "Ran a command"],
  ["mcpToolCall", '{"server":"db","tool":"find","arguments":{"tool":"shovel"}}', "Used find"],
  ["mcpToolCall", '{"arguments":{"tool":"shovel"},"server":"db","tool":"find"}', "Used find"],
  ["mcpToolCall", '{"server":"db","tool":"find","arguments":{"to', "Used find"],
  ["mcpToolCall", '{"server":"db","arguments":{"tool":"shovel"}}', "Used mcpToolCall"],
];

test("a finished call reads as a past-tense sentence for every agent", () => {
  for (const [name, input, title] of FINISHED) {
    assert.equal(toolRowTitle(tool(name, input, false)), title, `${name} ${input}`);
  }
});

test("a running call reads in the present tense", () => {
  assert.equal(toolRowTitle(tool("Bash", '{"command":"pnpm test"}', null)), "Running `pnpm test`");
  assert.equal(toolRowTitle(tool("Read", '{"file_path":"a.ts"}', null)), "Reading a.ts");
});

test("a failed call keeps the past tense", () => {
  assert.equal(toolRowTitle(tool("Bash", '{"command":"make"}', true)), "Ran `make`");
});

test("the title never carries raw json or the wrapper", () => {
  const title = toolRowTitle(
    tool("commandExecution", '{"command":"/bin/bash -lc \\"ls\\""}', false),
  );

  assert.ok(!title.includes("{") && !title.includes("bash -lc"));
});
