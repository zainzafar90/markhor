export type FakeVoiceMode = {
  /* what voice mode asked of the shell, with page clocks */
  calls: { starts: number; stops: number; cancels: number };
  speaks: { text: string; at: number }[];
  /* wall time the recognizer was told to stop; its final result follows */
  stoppedAt: number[];
  /* performance.now() when each finished reply's Read aloud button appeared */
  turnEnds: number[];
  /* live listeners on the recognizer and on the speech events */
  listeners(): { recognizer: number; speech: number };
  emit(event: object): void;
  /* the voice reports the current piece finished */
  endSpeech(): void;
  hide(): void;
};

declare global {
  interface Window {
    zenroVoiceMode?: FakeVoiceMode;
  }
}

/* init script: the app's recognizer and voice without a mic or speaker; self-contained */
export function installFakeVoiceMode(): void {
  const recognizer = new Set<(event: unknown) => void>();
  const speech = new Set<(event: unknown) => void>();
  const calls = { starts: 0, stops: 0, cancels: 0 };
  const stoppedAt: number[] = [];
  const speaks: FakeVoiceMode["speaks"] = [];
  const turnEnds: number[] = [];
  let said = "";
  const emit = (event: unknown): void => {
    if (typeof event === "object" && event !== null && Reflect.get(event, "kind") === "partial") {
      said = String(Reflect.get(event, "text"));
    }

    for (const listener of Array.from(recognizer)) {
      listener(event);
    }
  };

  /* a finished reply is where the Read aloud button shows up */
  const watch = new MutationObserver(() => {
    const count = document.querySelectorAll('button[aria-label="Read this reply aloud"]').length;

    while (turnEnds.length < count) {
      turnEnds.push(performance.now());
    }
  });

  document.addEventListener("DOMContentLoaded", () =>
    watch.observe(document.body, { childList: true, subtree: true }),
  );
  Object.defineProperty(window, "__zenroShell", {
    value: {
      dictation: {
        start() {
          calls.starts += 1;
          said = "";
          queueMicrotask(() => emit({ kind: "listening" }));

          return Promise.resolve();
        },
        stop() {
          calls.stops += 1;
          stoppedAt.push(Date.now());
          queueMicrotask(() => emit({ kind: "final", text: said }));

          return Promise.resolve();
        },
        cancel() {
          calls.cancels += 1;

          return Promise.resolve();
        },
        languages: () => Promise.resolve([]),
        openSettings: () => Promise.resolve(),
        subscribe(listener: (event: unknown) => void) {
          recognizer.add(listener);

          return () => recognizer.delete(listener);
        },
      },
      speech: {
        speak(text: string) {
          speaks.push({ text, at: performance.now() });

          return Promise.resolve();
        },
        pause: () => Promise.resolve(),
        resume: () => Promise.resolve(),
        stop: () => Promise.resolve(),
        subscribe(listener: (event: unknown) => void) {
          speech.add(listener);

          return () => speech.delete(listener);
        },
      },
    },
  });
  window.zenroVoiceMode = {
    calls,
    speaks,
    stoppedAt,
    turnEnds,
    listeners: () => ({ recognizer: recognizer.size, speech: speech.size }),
    emit,
    endSpeech() {
      for (const listener of Array.from(speech)) {
        listener({ kind: "ended" });
      }
    },
    hide() {
      Object.defineProperty(document, "visibilityState", { value: "hidden", configurable: true });
      document.dispatchEvent(new Event("visibilitychange"));
    },
  };
}
