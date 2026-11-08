import assert from "node:assert/strict";
import { test } from "node:test";

import { createTerminalHandoff, handoffPaste } from "./terminal-handoff.ts";

test("a queued command is taken once, by its own chat", () => {
  const handoff = createTerminalHandoff(1_000);

  handoff.queue("chat-a", "ls -la", 0);

  assert.equal(handoff.take("chat-b", 1), null);
  assert.equal(handoff.take("chat-a", 1), "ls -la");
  assert.equal(handoff.take("chat-a", 2), null);
});

test("a command nobody took in time is dropped", () => {
  const handoff = createTerminalHandoff(1_000);

  handoff.queue("chat-a", "ls", 0);

  assert.equal(handoff.take("chat-a", 1_001), null);
});

test("trailing newlines are cut so the last line never runs", () => {
  const handoff = createTerminalHandoff(1_000);

  handoff.queue("chat-a", "cd app\nmake\n\n", 0);

  assert.equal(handoff.take("chat-a", 1), "cd app\nmake");
});

test("a new command replaces the waiting one and wakes listeners", () => {
  const handoff = createTerminalHandoff(1_000);
  let woken = 0;
  const stop = handoff.subscribe(() => {
    woken += 1;
  });

  handoff.queue("chat-a", "one", 0);
  handoff.queue("chat-a", "two", 1);
  stop();
  handoff.queue("chat-a", "three", 2);

  assert.equal(woken, 2);
  assert.equal(handoff.take("chat-a", 3), "three");
});

test("several lines paste only where the shell holds them until Enter", () => {
  assert.equal(handoffPaste("cd app\nmake", false), null);
  assert.equal(handoffPaste("cd app\nmake", true), "cd app\nmake");
  assert.equal(handoffPaste("make", false), "make");
});
