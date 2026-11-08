import assert from "node:assert/strict";
import { test } from "node:test";

import { ADDED_AT_END, HINT, noticeForFailure } from "./dictation-notice.ts";

test("a denied app mic points to System Settings and offers to open it", () => {
  const notice = noticeForFailure({ reason: "denied", message: "x" }, "desktop");

  assert.equal(
    notice.text,
    "Allow Microphone and Speech Recognition for Markhor in System Settings → Privacy & Security",
  );
  assert.equal(notice.action, "open-settings");
  assert.equal(notice.kind, "error");
});

test("a denied browser mic uses the browser's words and has no Settings button", () => {
  const notice = noticeForFailure(
    { reason: "denied", message: "Allow it in the site settings" },
    "browser",
  );

  assert.equal(notice.text, "Allow it in the site settings");
  assert.equal(notice.action, null);
});

test("a busy mic and an unsupported language keep the recognizer's own message", () => {
  assert.equal(
    noticeForFailure({ reason: "busy", message: "Microphone is busy" }, "desktop").text,
    "Microphone is busy",
  );
  assert.equal(
    noticeForFailure({ reason: "unsupported-language", message: "No on-device German" }, "browser")
      .text,
    "No on-device German",
  );
});

test("a desktop language with no assets points to System Settings", () => {
  const notice = noticeForFailure(
    { reason: "unsupported-language", message: "No on-device German" },
    "desktop",
  );

  assert.equal(
    notice.text,
    "No on-device German; add the language in System Settings → Keyboard → Dictation",
  );
  assert.equal(notice.action, "open-settings");
});

test("no speech is a plain note, not an error", () => {
  const notice = noticeForFailure({ reason: "no-speech", message: "ignored" }, "browser");

  assert.deepEqual(notice, { kind: "info", text: "No speech heard", action: null });
});

test("the fixed notes read as the spec words them", () => {
  assert.equal(HINT.text, "Hold to talk, or tap to start");
  assert.equal(ADDED_AT_END.text, "Added at the end");
});
