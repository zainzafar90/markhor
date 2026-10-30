export type FakeVoiceMode = {
  calls: { starts: number; stops: number; cancels: number };
  speaks: { text: string; at: number }[];
  /* wall clock, Date.now */
  stoppedAt: number[];
  /* page clock, performance.now */
  turnEnds: number[];
  listeners(): { recognizer: number; speech: number };
  emit(event: object): void;
  endSpeech(): void;
  hide(): void;
};

declare global {
  interface Window {
    markhorVoiceMode?: FakeVoiceMode;
  }
}

/* self-contained: runs inside the page */
export function installFakeVoiceMode(): void {
  const recognizer = new Set<(event: unknown) => void>();
  const speech = new Set<(event: unknown) => void>();
  const calls = { starts: 0, stops: 0, cancels: 0 };
  const stoppedAt: number[] = [];
  const speaks: FakeVoiceMode["speaks"] = [];
  const turnEnds: number[] = [];
  let said = "";
  /* the page drops messages from a take the shell did not name */
  let take = 0;
  const emit = (event: unknown): void => {
    if (typeof event === "object" && event !== null && Reflect.get(event, "kind") === "partial") {
      said = String(Reflect.get(event, "text"));
    }

    for (const listener of Array.from(recognizer)) {
      listener({ take, ...(typeof event === "object" ? event : {}) });
    }
  };

  const watch = new MutationObserver(() => {
    const count = document.querySelectorAll('button[aria-label="Read this reply aloud"]').length;

    while (turnEnds.length < count) {
      turnEnds.push(performance.now());
    }
  });

  document.addEventListener("DOMContentLoaded", () =>
    watch.observe(document.body, { childList: true, subtree: true }),
  );
  Object.defineProperty(window, "__markhorShell", {
    value: {
      dictation: {
        start() {
          calls.starts += 1;
          take += 1;
          said = "";
          queueMicrotask(() => emit({ kind: "listening" }));

          return Promise.resolve(take);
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
  window.markhorVoiceMode = {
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
