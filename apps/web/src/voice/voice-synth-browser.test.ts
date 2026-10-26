import assert from "node:assert/strict";
import { test } from "node:test";

import {
  browserSynthesizer,
  pickVoice,
  type BrowserSpeech,
  type SpeakRequest,
  type VoiceInfo,
} from "./voice-synth-browser.ts";

function voice(id: string, lang: string, extra: Partial<VoiceInfo> = {}): VoiceInfo {
  return { id, lang, localService: true, isDefault: false, ...extra };
}

test("a remote voice is never picked even when it is the system default", () => {
  const remote = voice("g", "en-US", { localService: false, isDefault: true });
  const local = voice("a", "en-GB");

  assert.equal(pickVoice([remote, local], null, "en-US")?.id, "a");
});

test("with no on-device voice nothing is picked", () => {
  assert.equal(pickVoice([voice("g", "en-US", { localService: false })], null, "en-US"), null);
  assert.equal(pickVoice([], null, "en-US"), null);
});

test("the requested language wins, exact tag first and then the same language", () => {
  const voices = [voice("us", "en-US"), voice("gb", "en-GB"), voice("de", "de-DE")];

  assert.equal(pickVoice(voices, "en-GB", "en-US")?.id, "gb");
  assert.equal(pickVoice(voices, "de", "en-US")?.id, "de");
  assert.equal(pickVoice(voices, "de_DE", "en-US")?.id, "de");
});

test("a language with no on-device voice falls back to the system voice, not silence", () => {
  const voices = [voice("us", "en-US", { isDefault: true }), voice("gb", "en-GB")];

  assert.equal(pickVoice(voices, "ja-JP", "en-US")?.id, "us");
});

test("without a requested language the local default voice is used", () => {
  const voices = [voice("a", "fr-FR"), voice("b", "en-US", { isDefault: true })];

  assert.equal(pickVoice(voices, null, "fr-FR")?.id, "b");
});

test("without a default the page language chooses, then the first local voice", () => {
  const voices = [voice("a", "fr-FR"), voice("b", "en-US")];

  assert.equal(pickVoice(voices, null, "en-GB")?.id, "b");
  assert.equal(pickVoice(voices, null, "ko-KR")?.id, "a");
});

type Fake = {
  api: BrowserSpeech;
  requests: SpeakRequest[];
  finish(): void;
  fail(message: string): void;
  calls: string[];
  setVoices(next: VoiceInfo[]): void;
};

function fakeApi(initial: VoiceInfo[]): Fake {
  let voices = initial;
  let events: { onEnd(): void; onError(message: string): void } | null = null;
  const listeners = new Set<() => void>();
  const requests: SpeakRequest[] = [];
  const calls: string[] = [];

  return {
    requests,
    calls,
    finish: () => events?.onEnd(),
    fail: (message) => events?.onError(message),
    setVoices(next) {
      voices = next;
      listeners.forEach((listener) => listener());
    },
    api: {
      voices: () => voices,
      onVoicesChanged(listener) {
        listeners.add(listener);

        return () => listeners.delete(listener);
      },
      speak(request, next) {
        requests.push(request);
        events = next;

        return {
          pause: () => calls.push("pause"),
          resume: () => calls.push("resume"),
          cancel: () => calls.push("cancel"),
        };
      },
    },
  };
}

function synth(fake: Fake, language: string | null = null) {
  return browserSynthesizer({
    api: fake.api,
    language: () => language,
    pageLanguage: () => "en-US",
  });
}

test("availability says there is no on-device voice when only remote ones exist", () => {
  const fake = fakeApi([voice("g", "en-US", { localService: false })]);

  assert.deepEqual(synth(fake).availability(), {
    kind: "none",
    message: "No on-device voice here",
  });
});

test("availability is ready once a local voice is listed", () => {
  const fake = fakeApi([voice("a", "en-US")]);

  assert.deepEqual(synth(fake).availability(), { kind: "ready" });
});

test("listeners hear voices that arrive after the page loads", () => {
  const fake = fakeApi([]);
  const speech = synth(fake);
  let heard = 0;

  speech.subscribe(() => (heard += 1));
  fake.setVoices([voice("a", "en-US")]);
  assert.equal(heard, 1);
  assert.deepEqual(speech.availability(), { kind: "ready" });
});

test("speaking hands the text, speed, language and the local voice to the browser", () => {
  const fake = fakeApi([voice("g", "en-US", { localService: false }), voice("a", "en-US")]);

  synth(fake, "en-US").speak("hello", 1.25, { onEnd() {}, onError() {} });
  assert.deepEqual(fake.requests, [{ text: "hello", rate: 1.25, lang: "en-US", voiceId: "a" }]);
});

test("speaking with no local voice throws instead of using a remote one", () => {
  const fake = fakeApi([voice("g", "en-US", { localService: false })]);

  assert.throws(
    () => synth(fake).speak("hello", 1, { onEnd() {}, onError() {} }),
    /No on-device voice here/,
  );
  assert.equal(fake.requests.length, 0);
});

test("the browser's end event reaches the caller", () => {
  const fake = fakeApi([voice("a", "en-US")]);
  let ended = 0;

  synth(fake).speak("x", 1, { onEnd: () => (ended += 1), onError() {} });
  fake.finish();
  assert.equal(ended, 1);
});

test("a browser error reaches the caller with its message", () => {
  const fake = fakeApi([voice("a", "en-US")]);
  const errors: string[] = [];

  synth(fake).speak("x", 1, { onEnd() {}, onError: (failure) => errors.push(failure.message) });
  fake.fail("synthesis-failed");
  assert.deepEqual(errors, ["The voice failed: synthesis-failed"]);
});

test("pause, resume and cancel go straight to the browser", () => {
  const fake = fakeApi([voice("a", "en-US")]);
  const handle = synth(fake).speak("x", 1, { onEnd() {}, onError() {} });

  handle.pause();
  handle.resume();
  handle.cancel();
  assert.deepEqual(fake.calls, ["pause", "resume", "cancel"]);
});
