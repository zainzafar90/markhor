import assert from "node:assert/strict";
import { test } from "node:test";

import { mediaKind, mediaName } from "./rich-media-rules.ts";

test("audio and video are told apart by extension, any case", () => {
  assert.equal(mediaKind("a/talk.MP3"), "audio");
  assert.equal(mediaKind("clip.webm"), "video");
  assert.equal(mediaKind("pic.png"), null);
  assert.equal(mediaKind("mp3"), null);
});

test("the name is the last path part", () => {
  assert.equal(mediaName("out/talk.mp3"), "talk.mp3");
  assert.equal(mediaName("talk.mp3"), "talk.mp3");
});
