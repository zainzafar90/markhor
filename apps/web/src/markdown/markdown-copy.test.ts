import assert from "node:assert/strict";
import { test } from "node:test";

import { copyCode, copyLabel, type CopyEnvironment } from "./markdown-copy.ts";

function environment(overrides: Partial<CopyEnvironment>): CopyEnvironment & { log: string[] } {
  const log: string[] = [];

  return {
    log,
    secure: true,
    writeText: async (text) => {
      log.push(`write:${text}`);
    },
    selectText: () => {
      log.push("select");
      return true;
    },
    ...overrides,
  };
}

test("a secure context copies with the clipboard", async () => {
  const env = environment({});

  assert.deepEqual(await copyCode("let a", env), { kind: "copied" });
  assert.deepEqual(env.log, ["write:let a"]);
});

test("no secure context selects the text instead", async () => {
  const env = environment({ secure: false });

  assert.deepEqual(await copyCode("let a", env), { kind: "selected" });
  assert.deepEqual(env.log, ["select"]);
});

test("no clipboard API selects the text instead", async () => {
  const env = environment({ writeText: null });

  assert.deepEqual(await copyCode("let a", env), { kind: "selected" });
});

test("a refused clipboard write falls back to selecting", async () => {
  const env = environment({
    writeText: () => Promise.reject(new Error("NotAllowedError")),
  });

  assert.deepEqual(await copyCode("let a", env), { kind: "selected" });
});

test("when nothing works the failure is reported", async () => {
  const env = environment({ secure: false, selectText: () => false });
  const result = await copyCode("let a", env);

  assert.equal(result.kind, "failed");
  assert.equal(copyLabel(result), "Copy is not available here");
  assert.equal(copyLabel(null), "Copy");
});
