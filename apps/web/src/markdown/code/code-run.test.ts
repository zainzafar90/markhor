import assert from "node:assert/strict";
import { test } from "node:test";

import { asksBeforeRun, saveAsksBeforeRun } from "./code-run-setting.ts";
import { type SettingStorage } from "../../settings/device-storage.ts";
import { isShellLanguage, lineCountLabel, runCommandMessage } from "./code-run.ts";

function memoryStorage(): SettingStorage {
  const items = new Map<string, string>();

  return {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => {
      items.set(key, value);
    },
    removeItem: (key) => {
      items.delete(key);
    },
  };
}

function deny(): never {
  throw new Error("denied");
}

const broken: SettingStorage = { getItem: deny, setItem: deny, removeItem: deny };

test("only shell fences offer Run", () => {
  for (const language of ["bash", "sh", "zsh", "shell", "console", "Bash", " sh "]) {
    assert.equal(isShellLanguage(language), true, language);
  }

  for (const language of [null, "", "ts", "powershell", "bashrc", "text"]) {
    assert.equal(isShellLanguage(language), false, String(language));
  }
});

test("the Run message wraps the command in a bash fence", () => {
  assert.equal(
    runCommandMessage("pnpm test\n"),
    "Run this command and show me the output:\n\n```bash\npnpm test\n```",
  );
});

test("a command with backticks gets a longer fence", () => {
  assert.equal(
    runCommandMessage("echo ```\necho `date`"),
    "Run this command and show me the output:\n\n````bash\necho ```\necho `date`\n````",
  );
});

test("line counts read naturally", () => {
  assert.equal(lineCountLabel(1), "1 line");
  assert.equal(lineCountLabel(12), "12 lines");
});

test("the confirm sheet is on until turned off", () => {
  const storage = memoryStorage();

  assert.equal(asksBeforeRun(storage), true);
  assert.equal(saveAsksBeforeRun(storage, false), true);
  assert.equal(asksBeforeRun(storage), false);
  assert.equal(saveAsksBeforeRun(storage, true), true);
  assert.equal(asksBeforeRun(storage), true);
});

test("storage that fails keeps asking and reports the failed save", () => {
  assert.equal(asksBeforeRun(null), true);
  assert.equal(asksBeforeRun(broken), true);
  assert.equal(saveAsksBeforeRun(broken, false), false);
  assert.equal(saveAsksBeforeRun(null, false), false);
});
