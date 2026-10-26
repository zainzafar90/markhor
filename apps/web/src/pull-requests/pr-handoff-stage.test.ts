import assert from "node:assert/strict";
import { test } from "node:test";

import { registerUpdater } from "../composer/composer-insert.ts";
import { buildAddressReview } from "./pr-handoff-address-review.ts";
import { comment, header, thread } from "./pr-handoff-fixture.ts";
import { stageHandoff } from "./pr-handoff-stage.ts";

function block(body: string): string {
  return `<!-- zenro-handoff:fix-checks -->\n${body}\n<!-- /zenro-handoff:fix-checks -->`;
}

function openComposer(chat: string, start: string): { text: () => string; stop: () => void } {
  let text = start;
  const stop = registerUpdater(chat, (change) => {
    text = change(text);
  });

  return { text: () => text, stop };
}

test("staging puts the block below the user's text and sends nothing", () => {
  const box = openComposer("chat-a", "please look");
  const result = stageHandoff(
    "chat-a",
    "fix-checks",
    "<!-- zenro-handoff:fix-checks -->\nx\n<!-- /zenro-handoff:fix-checks -->",
  );

  box.stop();

  assert.deepEqual(result, { kind: "staged" });
  assert.ok(box.text().startsWith("please look\n\n<!-- zenro-handoff:fix-checks -->"));
});

test("pressing twice keeps one block and the user's edits around it", () => {
  const box = openComposer("chat-b", "");
  stageHandoff("chat-b", "fix-checks", block("one"));
  stageHandoff("chat-b", "fix-checks", block("two"));
  box.stop();

  assert.equal(box.text().split("zenro-handoff:fix-checks -->").length, 3);
  assert.ok(box.text().includes("two") && !box.text().includes("one"));
});

test("a storage failure is reported, never swallowed", () => {
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: {
      getItem: () => null,
      setItem: () => {
        throw new Error("quota");
      },
      removeItem: () => undefined,
    },
  });

  const result = stageHandoff("chat-none", "fix-checks", "block");

  assert.equal(result.kind, "failed");
});

test("staging 20 threads with 10 comments each takes under 50 ms", () => {
  const threads = Array.from({ length: 20 }, (_, index) =>
    thread(
      `t${index}`,
      Array.from({ length: 10 }, (_item, at) => comment(`comment ${at} ${"word ".repeat(150)}`)),
    ),
  );
  const box = openComposer("chat-perf", "my notes");
  const timings: number[] = [];

  for (let run = 0; run < 20; run += 1) {
    const from = performance.now();

    stageHandoff("chat-perf", "address-review", buildAddressReview(header(), threads));
    timings.push(performance.now() - from);
  }

  box.stop();
  timings.sort((a, b) => a - b);

  assert.ok((timings[18] ?? 1_000) < 50, `p95 was ${timings[18]} ms`);
});
