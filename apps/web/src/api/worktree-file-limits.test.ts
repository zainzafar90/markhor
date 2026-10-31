import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

test("worktree review files stay within the engineering limit", async () => {
  const files = [
    "apps/web/src/deck/card/deck-card.css",
    "apps/web/src/contract/conversation/conversation-contract.ts",
    "apps/web/src/transcript/view/use-transcript-scroll.ts",
    "crates/server/src/import/import-write.rs",
    "crates/server/src/server-start.rs",
  ];

  for (const path of files) {
    const text = await readFile(new URL(`../../../../${path}`, import.meta.url), "utf8");
    const lines = text.trimEnd().split("\n").length;

    assert.ok(lines <= 200, `${path}: ${lines} lines`);
  }
});

test("the two reviewed comments keep every word within the comment limit", async () => {
  for (const path of [
    "crates/server/src/conversation/conversation-project-insert.rs",
    "crates/server/src/worktree/create/worktree-env-write.rs",
  ]) {
    const text = await readFile(new URL(`../../../../${path}`, import.meta.url), "utf8");

    for (const comment of text.matchAll(/\/\*([\s\S]*?)\*\//g)) {
      const body = comment[1];

      assert.ok(body !== undefined);
      assert.ok(body.trim().split(/\s+/).length <= 8, `${path}: ${body}`);
    }
  }
});

test("debug performance gate is enabled by default", async () => {
  const source = await readFile(
    new URL(
      "../../../../crates/server/src/worktree/admission/worktree-debug-performance-tests.rs",
      import.meta.url,
    ),
    "utf8",
  );

  assert.ok(source.includes("#[tokio::test]"));
  assert.equal(source.includes("#[ignore"), false);
});
