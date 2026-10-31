import assert from "node:assert/strict";
import { test } from "node:test";

import { registerUpdater } from "../../composer/composer-insert.ts";
import { buildAddressReview } from "./pr-handoff-address-review.ts";
import { comment, header, thread } from "./pr-handoff-fixture.ts";
import { stageHandoff } from "./pr-handoff-stage.ts";

function block(body: string): string {
  return `<!-- markhor-handoff:fix-checks -->\n${body}\n<!-- /markhor-handoff:fix-checks -->`;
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
    "<!-- markhor-handoff:fix-checks -->\nx\n<!-- /markhor-handoff:fix-checks -->",
  );

  box.stop();

  assert.deepEqual(result, { kind: "staged" });
  assert.ok(box.text().startsWith("please look\n\n<!-- markhor-handoff:fix-checks -->"));
});

test("pressing twice keeps one block and the user's edits around it", () => {
  const box = openComposer("chat-b", "");
  stageHandoff("chat-b", "fix-checks", block("one"));
  stageHandoff("chat-b", "fix-checks", block("two"));
  box.stop();

  assert.equal(box.text().split("markhor-handoff:fix-checks -->").length, 3);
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

test("staging 20 threads with 10 comments each reads each body once per staging", () => {
  let bodyReads = 0;
  const threads = Array.from({ length: 20 }, (_, index) =>
    thread(
      `t${index}`,
      Array.from({ length: 10 }, (_item, at) => {
        const body = `comment ${at} ${"word ".repeat(150)}`;
        const entry = comment(body);

        Object.defineProperty(entry, "body", {
          get() {
            bodyReads += 1;

            return body;
          },
        });

        return entry;
      }),
    ),
  );
  const box = openComposer("chat-perf", "my notes");

  for (let run = 0; run < 20; run += 1) {
    assert.deepEqual(
      stageHandoff("chat-perf", "address-review", buildAddressReview(header(), threads)),
      { kind: "staged" },
    );

    assert.equal(bodyReads, (run + 1) * 200);
  }

  box.stop();
  assert.ok(box.text().startsWith("my notes\n\n<!-- markhor-handoff:address-review -->"));
  assert.equal(box.text().split("<!-- markhor-handoff:address-review -->").length, 2);
  assert.ok(box.text().length <= 60_100);
});
