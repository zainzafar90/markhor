import assert from "node:assert/strict";
import { test } from "node:test";

import { imagesNoteText } from "./images-note-text.ts";

test("the note follows what the model list says about image input", () => {
  assert.match(imagesNoteText(true), /reads images/);
  assert.match(imagesNoteText(false), /cannot read images/);
  assert.match(imagesNoteText(null), /not known/);
});
