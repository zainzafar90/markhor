import assert from "node:assert/strict";
import { test } from "node:test";

import { voiceBlockReason, type BlockInput } from "./voice-mode-block.ts";

const ready: BlockInput = {
  synth: { kind: "ready" },
  recognizer: true,
  desktopApp: false,
  browserSpeechApi: true,
  awaiting: false,
};

test("a device with a voice, a recognizer and nothing waiting can start", () => {
  assert.equal(voiceBlockReason(ready), null);
});

test("a browser that has speech recognition but no opt-in is pointed to Settings and told where audio goes", () => {
  const reason = voiceBlockReason({ ...ready, recognizer: false });

  assert.match(reason ?? "", /Settings/);
  assert.match(reason ?? "", /speech service/);
});

test("a browser with no speech recognition at all is told what would work", () => {
  const reason = voiceBlockReason({ ...ready, recognizer: false, browserSpeechApi: false });

  assert.match(reason ?? "", /Markhor app/);
});

test("the app without a recognizer is a fault, reported as such", () => {
  const reason = voiceBlockReason({ ...ready, recognizer: false, desktopApp: true });

  assert.match(reason ?? "", /microphone/);
});

test("no on-device voice is explained with the voice's own message", () => {
  assert.equal(
    voiceBlockReason({ ...ready, synth: { kind: "blocked", message: "No on-device voice here" } }),
    "No on-device voice here",
  );
});

test("a device that cannot speak at all says so", () => {
  assert.match(voiceBlockReason({ ...ready, synth: { kind: "none" } }) ?? "", /speak/);
});

test("an approval or question waiting blocks the start with the needs-you line", () => {
  assert.equal(
    voiceBlockReason({ ...ready, awaiting: true }),
    "The agent needs you; it's on screen",
  );
});
