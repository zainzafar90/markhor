import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { activityLabel } from "./activity-label.ts";
import { toolLabel } from "./activity-tool-label.ts";

type Tool = Extract<Block, { kind: "tool" }>;

function tool(name: string, input: string, isError: boolean | null = null, ordinal = 1): Tool {
  return {
    block_id: `tool:r:${ordinal}`,
    ordinal,
    command_id: null,
    run_id: "r",
    kind: "tool",
    tool_id: `t${ordinal}`,
    name,
    input_preview: input,
    input_blob_id: null,
    is_error: isError,
    output_preview: null,
    blob_id: null,
  };
}

function reasoning(text: string): Block {
  return {
    block_id: "rsn:r:0",
    ordinal: 2,
    command_id: null,
    run_id: "r",
    kind: "reasoning",
    text,
  };
}

function reply(text: string): Block {
  return {
    block_id: "txt:r:0",
    ordinal: 3,
    command_id: null,
    run_id: "r",
    kind: "assistant_text",
    text,
  };
}

test("bash tool reads as running its command", () => {
  assert.equal(toolLabel(tool("Bash", '{"command":"pnpm test"}')), "Running `pnpm test`");
});

test("edit tool names the file it edits", () => {
  assert.equal(toolLabel(tool("Edit", '{"file_path":"src/app.tsx"}')), "Editing src/app.tsx");
});

test("codex file change names the first changed path", () => {
  const input = '{"changes":[{"kind":"add","path":"a.rs"}]}';

  assert.equal(toolLabel(tool("fileChange", input)), "Editing a.rs");
});

test("read, search and fetch tools use their own verbs", () => {
  assert.equal(toolLabel(tool("Read", '{"file_path":"a.ts"}')), "Reading a.ts");
  assert.equal(toolLabel(tool("Grep", '{"pattern":"foo"}')), "Searching for `foo`");
  assert.equal(
    toolLabel(tool("WebFetch", '{"url":"https://example.com/docs"}')),
    "Fetching example.com",
  );
});

test("todo tools say the to-do list is being updated", () => {
  assert.equal(toolLabel(tool("TodoWrite", '{"todos":[]}')), "Updating the to-do list");
});

test("a sub-agent tool shows its description", () => {
  const input = '{"description":"Find callers","prompt":"long"}';

  assert.equal(toolLabel(tool("Task", input)), "Running a sub-agent: Find callers");
  assert.equal(toolLabel(tool("Agent", "{}")), "Running a sub-agent");
});

test("a tool with an unknown name is called by that name", () => {
  assert.equal(toolLabel(tool("mcp__db__query", "{}")), "Using mcp__db__query");
});

test("an unreadable preview falls back to a plain verb", () => {
  assert.equal(toolLabel(tool("Bash", "")), "Running a command");
  assert.equal(toolLabel(tool("Edit", "{")), "Editing a file");
});

test("a running tool beats streaming thought", () => {
  const running = [tool("Bash", '{"command":"ls"}')];

  assert.equal(activityLabel(running, reasoning("**Thinking hard**")), "Running `ls`");
});

test("several running tools show the newest and a count", () => {
  const running = [
    tool("Read", '{"file_path":"a.ts"}', null, 4),
    tool("Read", '{"file_path":"b.ts"}', null, 5),
    tool("Read", '{"file_path":"c.ts"}', null, 6),
  ];

  assert.equal(activityLabel(running, null), "Reading c.ts and 2 more");
});

test("streaming thought shows its latest heading", () => {
  assert.equal(activityLabel([], reasoning("**Weighing options**\n\nbody")), "Weighing options");
});

test("empty thinking falls back to Thinking", () => {
  assert.equal(activityLabel([], reasoning("")), "Thinking");
});

test("a streaming reply says the reply is being written", () => {
  assert.equal(activityLabel([], reply("Here is")), "Writing the reply");
});

test("with nothing to go on the label is Working", () => {
  assert.equal(activityLabel([], null), "Working");
  assert.equal(activityLabel([], tool("Bash", "{}", false)), "Working");
});

test("the label never passes 120 characters", () => {
  const long = `{"command":"${"a".repeat(500)}"}`;

  assert.ok(activityLabel([tool("Bash", long)], null).length <= 120);
});

test("parallel tools keep the whole label within 120 characters", () => {
  const long = `{"command":"${"a".repeat(500)}"}`;
  const label = activityLabel([tool("Bash", "{}", null, 1), tool("Bash", long, null, 2)], null);

  assert.ok(label.length <= 120, String(label.length));
  assert.ok(label.endsWith(" and 1 more"), label);
});

test("secrets in a command are masked like the rest of the transcript", () => {
  const label = toolLabel(
    tool(
      "Bash",
      '{"command":"curl -H \\"Authorization: Bearer abcdef1234567890\\" https://x.dev"}',
    ),
  );

  assert.ok(!label.includes("abcdef1234567890"), label);
  assert.equal(
    toolLabel(tool("Bash", '{"command":"API_KEY=hunter2hunter2 npm run build"}')).includes(
      "hunter2",
    ),
    false,
  );
});

test("secrets in a thought line are masked", () => {
  const line = activityLabel([], reasoning("Using token sk-ant-abcdefghijklmnopqrstuvwxyz now."));

  assert.ok(!line.includes("abcdefghijklmnop"), line);
});

test("the label stays plain text even for markdown in a command", () => {
  assert.equal(
    toolLabel(tool("Bash", '{"command":"echo [x](http://evil) **b**"}')),
    "Running `echo [x](http://evil) **b**`",
  );
});

test("a cut MCP preview with arguments first does not name a tool from the arguments", () => {
  const cut = '{"arguments":{"tool":"inner","q":"x"},"server":"db","tool":"que';

  assert.equal(toolLabel(tool("mcpToolCall", cut)), "Using mcpToolCall");
});

test("a cut MCP preview with the tool first still names it", () => {
  const cut = '{"tool":"query","arguments":{"tool":"inner","q":"x';

  assert.equal(toolLabel(tool("mcpToolCall", cut)), "Using query");
});

test("a described command labels the live activity by its description", () => {
  const facts = { kind: "command", target: "pnpm lint", added: null, removed: null } as const;
  const described = {
    ...tool("Bash", '{"command":"pnpm lint"}'),
    facts: { ...facts, description: "Run the lint" },
  };

  assert.equal(toolLabel(described), "Run the lint");
});
