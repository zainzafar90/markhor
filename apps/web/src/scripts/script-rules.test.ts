import assert from "node:assert/strict";
import { test } from "node:test";

import { checkDrafts, editsAfterSave, MAX_SCRIPTS } from "./script-rules.ts";

test("a save that finished clears the edits it sent, and keeps newer ones", () => {
  const sent = [{ name: "a", command: "x", timeout: "600" }];
  const newer = [{ name: "a", command: "y", timeout: "600" }];

  assert.equal(editsAfterSave(sent, sent), null);
  assert.equal(editsAfterSave(newer, sent), newer);
});

const draft = (name: string, command = "pnpm test", timeout = "600") => ({
  name,
  command,
  timeout,
});

test("valid drafts become scripts with numeric timeouts", () => {
  assert.deepEqual(checkDrafts([draft("setup", "pnpm i", "60")]), {
    ok: true,
    scripts: [{ name: "setup", command: "pnpm i", timeout_secs: 60 }],
  });
});

test("names follow the server's slug rule so a save is never refused late", () => {
  for (const name of ["", "Test", "-x", "run tests"]) {
    assert.equal(checkDrafts([draft(name)]).ok, false, name);
  }
});

test("blank commands, bad timeouts, duplicates and too many are refused", () => {
  assert.equal(checkDrafts([draft("dev", "  ")]).ok, false);
  assert.equal(checkDrafts([draft("dev", "x", "0")]).ok, false);
  assert.equal(checkDrafts([draft("dev", "x", "1.5")]).ok, false);
  assert.equal(checkDrafts([draft("dev"), draft("dev")]).ok, false);

  const many = Array.from({ length: MAX_SCRIPTS + 1 }, (_, at) => draft(`s${at}`));

  assert.equal(checkDrafts(many).ok, false);
});
