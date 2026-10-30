export type FakeVoice = {
  /* what the page asked the app to say, with the page clock */
  speaks: { text: string; rate: number; at: number }[];
  stops(): number;
  /* live listeners on the app's speech events */
  listeners(): number;
  /* the app reports the current piece finished */
  end(): void;
};

declare global {
  interface Window {
    markhorVoice?: FakeVoice;
    markhorTapAt?: number;
  }
}

/* init script: the app's macOS voice without a speaker; self-contained */
export function installFakeVoice(): void {
  const listeners = new Set<(event: unknown) => void>();
  const speaks: FakeVoice["speaks"] = [];
  let stops = 0;

  window.addEventListener("pointerdown", (event) => (window.markhorTapAt = event.timeStamp), true);
  window.markhorVoice = {
    speaks,
    stops: () => stops,
    listeners: () => listeners.size,
    end() {
      for (const listener of Array.from(listeners)) {
        listener({ kind: "ended" });
      }
    },
  };
  Object.defineProperty(window, "__markhorShell", {
    value: {
      speech: {
        speak(text: string, rate: number) {
          speaks.push({ text, rate, at: performance.now() });

          return Promise.resolve();
        },
        pause: () => Promise.resolve(),
        resume: () => Promise.resolve(),
        stop() {
          stops += 1;

          return Promise.resolve();
        },
        subscribe(listener: (event: unknown) => void) {
          listeners.add(listener);

          return () => listeners.delete(listener);
        },
      },
    },
  });
}
