import assert from "node:assert/strict";
import { test } from "node:test";

import { voiceEnv } from "./voice-mode-fixture.ts";

test("withdrawing the browser opt-in mid-take cancels capture and frees the mic", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.mic.say("half a sent");
  env.options.consent = false;
  env.voice.recheck();

  assert.equal(env.view(), "off");
  assert.equal(env.mic.counts.cancels, 1);
  assert.deepEqual(env.held, { mic: 0, screen: 0 });
  assert.equal(env.notice(), "Voice mode stopped because browser speech was turned off");
});

test("a recheck with consent kept changes nothing", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.voice.recheck();

  assert.equal(env.view(), "listening");
  assert.equal(env.mic.counts.cancels, 0);
});
