import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/block-contract.ts";
import { hasAgentReply } from "./composer-quick-model.ts";

function blocks(kinds: Record<string, string>): (id: string) => Block | undefined {
  return (id) => {
    const kind = kinds[id];

    return kind === undefined ? undefined : ({ kind } as unknown as Block);
  };
}

test("an empty chat has no agent reply", () => {
  assert.equal(hasAgentReply([], blocks({})), false);
});

test("a chat with only the user's message has none yet", () => {
  assert.equal(hasAgentReply(["a"], blocks({ a: "user_text" })), false);
});

test("an assistant message counts as a reply", () => {
  const get = blocks({ a: "user_text", b: "assistant_text" });

  assert.equal(hasAgentReply(["a", "b"], get), true);
});

test("reasoning and tools alone are not a reply", () => {
  assert.equal(hasAgentReply(["a", "b"], blocks({ a: "reasoning", b: "tool" })), false);
});
