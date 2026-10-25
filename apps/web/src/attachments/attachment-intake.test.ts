import assert from "node:assert/strict";
import { test } from "node:test";

import {
  LARGE_PASTE_CHARS,
  namedFiles,
  pasteIntake,
  PASTED_TEXT_NAME,
} from "./attachment-intake.ts";

test("a 50,000 character paste becomes a text file attachment", () => {
  const intake = pasteIntake({ files: [], text: "x".repeat(50_000) }, false, 1);

  assert.equal(intake.kind, "text-file");
  assert.equal(intake.kind === "text-file" ? intake.file.name : "", PASTED_TEXT_NAME);
  assert.equal(intake.kind === "text-file" ? intake.file.size : 0, 50_000);
});

test("the inline modifier and short pastes stay in the text", () => {
  assert.equal(pasteIntake({ files: [], text: "x".repeat(50_000) }, true, 1).kind, "inline");
  assert.equal(
    pasteIntake({ files: [], text: "x".repeat(LARGE_PASTE_CHARS) }, false, 1).kind,
    "inline",
  );
});

test("pasted files win over the text that rides along", () => {
  const image = new File([new Uint8Array(4)], "", { type: "image/png" });
  const intake = pasteIntake({ files: [image], text: "<img>" }, false, 42);

  assert.equal(intake.kind, "files");
  assert.equal(intake.kind === "files" ? intake.files[0]?.name : "", "image-42.png");
});

test("named files and nameless non-images keep their names", () => {
  const named = new File(["a"], "shot.png", { type: "image/png" });
  const blob = new File(["a"], "", { type: "application/pdf" });

  assert.deepEqual(
    namedFiles([named, blob], 7).map((file) => file.name),
    ["shot.png", ""],
  );
});
