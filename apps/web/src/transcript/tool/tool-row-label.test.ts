import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { ToolFacts } from "../../contract/run/tool-facts-contract.ts";
import { rowKind, rowLabelOf, toolRowLabel } from "./tool-row-label.ts";

type Tool = Extract<Block, { kind: "tool" }>;

function facts(partial: Partial<ToolFacts>): ToolFacts {
  return { kind: "other", target: null, added: null, removed: null, ...partial };
}

function tool(name: string, input: string, isError: boolean | null, own?: ToolFacts): Tool {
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
    ...(own !== undefined && { facts: own }),
  };
}

function text(label: ReturnType<typeof toolRowLabel>): string {
  return label === null ? "" : [label.verb, label.target, label.counts].filter(Boolean).join(" ");
}

test("each kind names what it did with its target", () => {
  const cases: [Partial<ToolFacts>, string, string][] = [
    [{ kind: "command", target: "pnpm test" }, "Bash", "Ran pnpm test"],
    [{ kind: "read", target: "src/app.ts" }, "Read", "Read src/app.ts"],
    [
      { kind: "edit", target: "src/app.ts", added: 12, removed: 3 },
      "Edit",
      "Edited src/app.ts +12 −3",
    ],
    [{ kind: "edit", target: "src/new.ts", added: 9 }, "Write", "Wrote src/new.ts +9"],
    [{ kind: "search", target: "useQuery" }, "Grep", "Searched useQuery"],
    [{ kind: "web", target: "https://example.com/a/b" }, "WebFetch", "Fetched example.com"],
    [{ kind: "web", target: "rust async" }, "WebSearch", "Searched rust async"],
    [
      { kind: "mcp", target: "github.create_issue" },
      "mcp__github__create_issue",
      "Called github.create_issue",
    ],
    [{ kind: "agent", target: "review" }, "Task", "Started agent: review"],
  ];

  for (const [own, name, expected] of cases) {
    assert.equal(text(toolRowLabel(facts(own), name)), expected);
  }
});

test("a running call speaks in the present tense", () => {
  assert.equal(
    text(toolRowLabel(facts({ kind: "command", target: "ls" }), "Bash", "live")),
    "Running ls",
  );
  assert.equal(
    text(toolRowLabel(facts({ kind: "agent", target: "x" }), "Task", "live")),
    "Starting agent: x",
  );
});

test("a kind without a target still reads as a sentence", () => {
  assert.equal(text(toolRowLabel(facts({ kind: "command" }), "Bash")), "Ran a command");
  assert.equal(text(toolRowLabel(facts({ kind: "edit" }), "Edit")), "Edited a file");
});

test("a command target loses its shell wrapper and secrets", () => {
  const wrapped = facts({ kind: "command", target: "/bin/zsh -lc 'git status'" });

  assert.equal(toolRowLabel(wrapped, "Bash")?.target, "git status");

  const secret = facts({
    kind: "command",
    target: "curl -H 'Authorization: Bearer sk-abcdefghijklmnop1234'",
  });

  assert.equal(toolRowLabel(secret, "Bash")?.target?.includes("abcdefghijklmnop"), false);
});

test("todo, plan and unknown kinds fall back to the name-based title", () => {
  assert.equal(toolRowLabel(facts({ kind: "todo" }), "TodoWrite"), null);
  assert.equal(
    rowLabelOf(tool("Bash", '{"command":"pnpm test"}', false), false).verb,
    "Ran `pnpm test`",
  );
  assert.equal(rowLabelOf(tool("FancyTool", "{}", false), false).verb, "Used FancyTool");
  assert.equal(rowLabelOf(tool("FancyTool", "{}", null), true).verb, "Using FancyTool");
});

test("a row's kind comes from facts, or from the name on old rows", () => {
  assert.equal(rowKind(tool("Bash", "{}", false, facts({ kind: "mcp" }))), "mcp");
  assert.equal(rowKind(tool("Bash", "{}", false)), "command");
  assert.equal(rowKind(tool("webfetch", "{}", false)), "web");
  assert.equal(rowKind(tool("FancyTool", "{}", false)), "other");
});

test("a command with a description reads as that description", () => {
  const own = facts({ kind: "command", target: "pnpm lint", description: "Run the repo lint" });
  const label = toolRowLabel(own, "Bash", "done");

  assert.deepEqual(label, { verb: "Run the repo lint", target: null, counts: null, mono: false });
});

test("a command without one still shows the command", () => {
  const label = toolRowLabel(facts({ kind: "command", target: "pnpm lint" }), "Bash", "done");

  assert.equal(label?.verb, "Ran");
  assert.equal(label?.target, "pnpm lint");
});

test("a described command masks secrets and is cut to the label limit", () => {
  const own = facts({ kind: "command", description: `Deploy ${"x ".repeat(200)}` });
  const label = toolRowLabel(own, "Bash", "done");

  assert.ok((label?.verb.length ?? 0) <= 120);

  const key = facts({ kind: "command", description: "Use token=sk-abcdefghijklmnopqrstuvwx1234" });

  assert.ok(!(toolRowLabel(key, "Bash", "done")?.verb ?? "").includes("abcdefghijklmnop"));
});
