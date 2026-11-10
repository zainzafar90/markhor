import assert from "node:assert/strict";
import test from "node:test";

import type { RewindChoices } from "../rewind-choices.ts";
import { CANNOT_REWIND } from "./fork-gate.ts";
import { capChoicesForAgent } from "./rewind-gate.ts";

const on = { enabled: true } as const;
const base: RewindChoices = { chatOnly: on, chatAndFiles: on, filesOnly: null, ticked: ["a"] };

test("a forking agent keeps every choice", () => {
  assert.equal(capChoicesForAgent(base, true), base);
});

test("a non-forking agent keeps files only", () => {
  const capped = capChoicesForAgent(base, false);

  assert.deepEqual(capped.chatOnly, { enabled: false, reason: CANNOT_REWIND });
  assert.deepEqual(capped.chatAndFiles, { enabled: false, reason: CANNOT_REWIND });
  assert.deepEqual(capped.filesOnly, on);
  assert.deepEqual(capped.ticked, ["a"]);
});

test("files only keeps the preview's own refusal", () => {
  const no = { enabled: false, reason: "No files changed in these turns" } as const;
  const capped = capChoicesForAgent({ ...base, chatAndFiles: no, filesOnly: no }, false);

  assert.deepEqual(capped.filesOnly, no);
});
