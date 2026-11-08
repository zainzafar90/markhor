import assert from "node:assert/strict";
import { test } from "node:test";

import { speechNote } from "./voice-speech-note.ts";

test("the note names the Mac in the app and the browser elsewhere", () => {
  assert.match(speechNote(true), /this Mac/);
  assert.match(speechNote(false), /browser/);
});
