import assert from "node:assert/strict";
import { test } from "node:test";

import {
  chosenAcpAgent,
  chosenHarness,
  optionLabel,
  pickerFor,
  readRememberedHarness,
  rememberHarness,
  sessionHarnessChoice,
} from "./harness-choice.ts";
import { MARK_ART } from "./harness-mark-paths.ts";

test("cursor is a named agent with its own mark, and a lone cursor host is chosen", () => {
  assert.equal(optionLabel("cursor", []), "Cursor");
  assert.equal(MARK_ART.cursor.kind, "brand");
  assert.equal(chosenHarness(pickerFor(["cursor"], null)), "cursor");
});

const blocked = (): Storage => {
  throw new Error("SecurityError");
};

test("the picker is hidden when one harness is enabled", () => {
  const picker = pickerFor(["codex"], "claude");

  assert.deepEqual(picker, { kind: "single", harness: "codex" });
  assert.equal(chosenHarness(picker), "codex");
});

test("the picker preselects the default, or the remembered choice while enabled", () => {
  assert.deepEqual(pickerFor(["claude", "codex"], null), {
    kind: "choose",
    options: ["claude", "codex"],
    selected: "claude",
  });
  assert.equal(chosenHarness(pickerFor(["claude", "codex"], "codex")), "codex");
  assert.equal(chosenHarness(pickerFor(["claude", "codex"], "opencode")), "claude");
});

test("before the environment loads the server default is used", () => {
  const picker = pickerFor(null, "codex");

  assert.deepEqual(picker, { kind: "unknown" });
  assert.equal(chosenHarness(picker), null);
});

test("the remembered choice survives storage, and storage failures are ignored", () => {
  const values = new Map<string, string>();
  const storage = {
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => void values.set(key, value),
  };
  rememberHarness(() => storage, "opencode");
  assert.equal(
    readRememberedHarness(() => storage),
    "opencode",
  );
  assert.doesNotThrow(() => rememberHarness(blocked, "codex"));
  assert.equal(readRememberedHarness(blocked), null);
});

const HERMES = { id: "hermes", label: "Hermes" };
const AGENTS = [HERMES, { id: "gemini", label: "Gemini CLI" }];

test("each configured ACP agent is its own choice where the acp harness sits", () => {
  const picker = pickerFor(["claude", "acp", "fake"], null, AGENTS);

  assert.deepEqual(picker, {
    kind: "choose",
    options: ["claude", "acp:hermes", "acp:gemini", "fake"],
    selected: "claude",
  });
});

test("a chosen ACP agent gives the acp harness and its id, a native one gives no id", () => {
  const acp = pickerFor(["claude", "acp"], "acp:gemini", AGENTS);
  const native = pickerFor(["claude", "acp"], "claude", AGENTS);

  assert.equal(chosenHarness(acp), "acp");
  assert.equal(chosenAcpAgent(acp), "gemini");
  assert.equal(chosenHarness(native), "claude");
  assert.equal(chosenAcpAgent(native), null);
});

test("a lone ACP agent is a single choice that names it", () => {
  const picker = pickerFor(["acp"], null, [HERMES]);

  assert.deepEqual(picker, { kind: "single", harness: "acp", acpAgent: "hermes" });
  assert.equal(chosenAcpAgent(picker), "hermes");
});

test("a remembered ACP agent that is no longer configured falls back to the default", () => {
  const picker = pickerFor(["claude", "acp"], "acp:gone", AGENTS);

  assert.equal(chosenHarness(picker), "claude");
});

test("the acp harness with no agents contributes no choice", () => {
  assert.deepEqual(pickerFor(["acp"], null, []), { kind: "unknown" });
});

test("an agent shows its own label, and its id while the label is unknown", () => {
  assert.equal(optionLabel("acp:hermes", AGENTS), "Hermes");
  assert.equal(optionLabel("acp:other", AGENTS), "other");
  assert.equal(optionLabel("codex", AGENTS), "Codex");
});

test("a choice made while storage is blocked still holds, and says it was not saved", () => {
  const choice = sessionHarnessChoice(blocked);

  assert.equal(choice.choose("codex"), false);
  assert.equal(choice.read(), "codex");
});
