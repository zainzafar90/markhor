import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_IMAGE_BYTES } from "../contract/workspace/attachment-contract.ts";
import {
  canCaptureWindow,
  captureEncoding,
  isCaptureCancel,
  screenshotName,
} from "./window-capture-rules.ts";

test("a capture stays PNG up to the image limit and turns JPEG above it", () => {
  assert.equal(captureEncoding(MAX_IMAGE_BYTES), "image/png");
  assert.equal(captureEncoding(MAX_IMAGE_BYTES + 1), "image/jpeg");
});

test("a capture is named by the time it was taken, with its real extension", () => {
  assert.equal(screenshotName(1_700_000_000_000, "image/png"), "screenshot-1700000000000.png");
  assert.equal(screenshotName(5, "image/jpeg"), "screenshot-5.jpg");
});

test("closing the picker or denying permission is a quiet cancel, other errors are not", () => {
  assert.equal(isCaptureCancel(new DOMException("no", "NotAllowedError")), true);
  assert.equal(isCaptureCancel(new DOMException("closed", "AbortError")), true);
  assert.equal(isCaptureCancel(new DOMException("busy", "NotReadableError")), false);
  assert.equal(isCaptureCancel(new Error("boom")), false);
});

test("the action shows only on desktop browsers with display capture", () => {
  const desktop = { hasDisplayMedia: true, coarsePointer: false, userAgent: "Macintosh" };

  assert.equal(canCaptureWindow(desktop), true);
  assert.equal(canCaptureWindow({ ...desktop, hasDisplayMedia: false }), false);
  assert.equal(canCaptureWindow({ ...desktop, coarsePointer: true }), false);
  assert.equal(canCaptureWindow({ ...desktop, userAgent: "iPad; CPU OS 18" }), false);
});
