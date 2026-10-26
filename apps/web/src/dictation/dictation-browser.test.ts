import assert from "node:assert/strict";
import { test } from "node:test";

import {
  browserRecognizer,
  type BrowserRecognition,
  type RecognitionEvent,
} from "./dictation-browser.ts";
import type { RecognizerEvent } from "./dictation-recognizer.ts";

type Fake = BrowserRecognition & {
  started: number;
  aborted: number;
  stopped: number;
  fire(event: RecognitionEvent): void;
};

function fake(): Fake {
  const listeners: [string, (event: RecognitionEvent) => void][] = [];

  return {
    lang: "",
    continuous: false,
    interimResults: false,
    addEventListener: (type, listener) => void listeners.push([type, listener]),
    fire: (event) => {
      for (const [type, listener] of listeners) {
        if (type === event.type) {
          listener(event);
        }
      }
    },
    started: 0,
    stopped: 0,
    aborted: 0,
    start() {
      this.started += 1;
    },
    stop() {
      this.stopped += 1;
    },
    abort() {
      this.aborted += 1;
    },
  };
}

function results(...parts: [string, boolean][]): RecognitionEvent {
  return {
    type: "result",
    results: parts.map(([transcript, isFinal]) => Object.assign([{ transcript }], { isFinal })),
  };
}

function run() {
  const recognition = fake();
  const seen: RecognizerEvent[] = [];
  const take = browserRecognizer(() => recognition).start({ language: "en-GB" }, (event) =>
    seen.push(event),
  );

  return { recognition, seen, take };
}

test("a take asks for interim results in the chosen language", () => {
  const { recognition } = run();

  assert.equal(recognition.lang, "en-GB");
  assert.equal(recognition.interimResults, true);
  assert.equal(recognition.started, 1);
});

test("interim and final segments join into one growing partial", () => {
  const { recognition, seen } = run();

  recognition.fire({ type: "start" });
  recognition.fire(results(["hello ", true], ["wor", false]));

  assert.deepEqual(seen, [{ kind: "listening" }, { kind: "partial", text: "hello wor" }]);
});

test("stop ends with a final result holding everything heard", () => {
  const { recognition, seen, take } = run();

  recognition.fire(results(["hello ", true], ["world", false]));
  take.stop();
  recognition.fire({ type: "end" });

  assert.equal(recognition.stopped, 1);
  assert.deepEqual(seen.at(-1), { kind: "final", text: "hello world" });
});

test("the browser ending on its own still hands over what was said", () => {
  const { recognition, seen } = run();

  recognition.fire(results(["done talking", true]));
  recognition.fire({ type: "end" });

  assert.deepEqual(seen.at(-1), { kind: "final", text: "done talking" });
});

test("cancel aborts and nothing more is reported", () => {
  const { recognition, seen, take } = run();

  take.cancel();
  recognition.fire(results(["late", true]));
  recognition.fire({ type: "end" });

  assert.equal(recognition.aborted, 1);
  assert.deepEqual(seen, []);
});

test("browser cancellation waits for the recognition end before allowing playback", async () => {
  const { recognition, take } = run();
  const closing = take.cancel();

  assert.ok(closing instanceof Promise);

  let closed = false;

  closing.then(() => void (closed = true));
  await Promise.resolve();
  assert.equal(closed, false);
  recognition.fire({ type: "end" });
  assert.equal(await closing, true);
});

test("browser errors map to the same reasons as the app's", () => {
  const cases: [string, string][] = [
    ["not-allowed", "denied"],
    ["service-not-allowed", "denied"],
    ["audio-capture", "busy"],
    ["language-not-supported", "unsupported-language"],
    ["no-speech", "no-speech"],
    ["network", "unavailable"],
  ];

  for (const [error, reason] of cases) {
    const { recognition, seen } = run();

    recognition.fire({ type: "error", error });
    recognition.fire({ type: "end" });

    assert.equal(seen.length, 1, error);
    assert.deepEqual(seen[0]?.kind === "failed" && seen[0].failure.reason, reason, error);
  }
});

test("an abort the page asked for is not an error", () => {
  const { recognition, seen } = run();

  recognition.fire({ type: "error", error: "aborted" });

  assert.deepEqual(seen, []);
});
