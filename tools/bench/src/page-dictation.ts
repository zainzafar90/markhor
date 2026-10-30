export type FakeSpeech = {
  /* counts of what the page asked of the shell */
  calls: { starts: number; stops: number; cancels: number; languages: number };
  /* live listeners and live 125 ms ticks */
  alive(): { listeners: number; ticks: number };
  emit(event: unknown): void;
};

declare global {
  interface Window {
    markhorSpeech?: FakeSpeech;
    markhorPressAt?: number;
    markhorReleaseAt?: number;
  }
}

/* init script: the app's dictation without a microphone; self-contained */
export function installFakeSpeech(): void {
  const listeners = new Set<(event: unknown) => void>();
  const ticks = new Set<number>();
  const calls = { starts: 0, stops: 0, cancels: 0, languages: 0 };
  let said = "";
  /* the shell names each take, and the page drops other takes' messages */
  let take = 0;
  const emit = (event: unknown): void => {
    if (typeof event === "object" && event !== null && Reflect.get(event, "kind") === "partial") {
      said = String(Reflect.get(event, "text"));
    }

    for (const listener of listeners) {
      listener({ take, ...(typeof event === "object" ? event : {}) });
    }
  };
  const nativeSet = window.setInterval.bind(window);
  const nativeClear = window.clearInterval.bind(window);

  Object.defineProperty(window, "setInterval", {
    configurable: true,
    writable: true,
    value: (handler: TimerHandler, ms?: number, ...args: unknown[]): number => {
      const id = nativeSet(handler, ms, ...args);

      /* the take's own tick */
      if (ms === 125) {
        ticks.add(id);
      }

      return id;
    },
  });
  Object.defineProperty(window, "clearInterval", {
    configurable: true,
    writable: true,
    value: (id?: number): void => {
      if (id !== undefined) {
        ticks.delete(id);
      }

      nativeClear(id);
    },
  });
  window.addEventListener("pointerdown", (event) => (window.markhorPressAt = event.timeStamp), true);
  window.addEventListener("pointerup", (event) => (window.markhorReleaseAt = event.timeStamp), true);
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
          queueMicrotask(() => emit({ kind: "final", text: said }));
          return Promise.resolve();
        },
        cancel() {
          calls.cancels += 1;
          return Promise.resolve();
        },
        languages() {
          calls.languages += 1;
          return Promise.resolve([]);
        },
        openSettings: () => Promise.resolve(),
        subscribe(listener: (event: unknown) => void) {
          listeners.add(listener);

          return () => listeners.delete(listener);
        },
      },
    },
  });
  window.markhorSpeech = {
    calls,
    emit,
    alive: () => ({ listeners: listeners.size, ticks: ticks.size }),
  };
}

/* ms from the pointer going down to the Listening strip painted */
export async function listeningPainted(): Promise<number> {
  const bench = window.markhorBench;
  const pressedAt = window.markhorPressAt;

  if (!bench || pressedAt === undefined) {
    throw new Error("no bench probe or no pointerdown seen");
  }

  for (let frame = 0; frame < 600; frame += 1) {
    const stamp = await bench.paint();

    if (document.querySelector('[data-testid="dictation-strip"][data-phase="listening"]')) {
      return stamp.end - pressedAt;
    }
  }

  throw new Error("the strip never showed Listening");
}

/* ms from the pointer coming up to the words painted in the box */
export async function wordsPainted(expected: string): Promise<number> {
  const bench = window.markhorBench;
  const releasedAt = window.markhorReleaseAt;
  const box = document.querySelector<HTMLTextAreaElement>(".composer-input");

  if (!bench || releasedAt === undefined || !box) {
    throw new Error("no bench probe, no pointerup seen or no .composer-input");
  }

  for (let frame = 0; frame < 600; frame += 1) {
    const stamp = await bench.paint();

    if (box.value.includes(expected)) {
      return stamp.end - releasedAt;
    }
  }

  throw new Error("the words never reached the box");
}

/* sends partials at a steady rate; counts how often the strip's words changed */
export async function streamPartials(options: {
  perSecond: number;
  seconds: number;
}): Promise<{ changes: number; sent: number; windowMs: number }> {
  const speech = window.markhorSpeech;
  const strip = document.querySelector('[data-testid="dictation-strip"]');

  if (!speech || !strip) {
    throw new Error("no fake speech or no strip");
  }

  let changes = 0;
  let sent = 0;
  const observer = new MutationObserver((records) => {
    for (const record of records) {
      const target = record.target instanceof Element ? record.target : record.target.parentElement;

      if (target?.closest(".dictation-partial")) {
        changes += 1;
      }
    }
  });
  const started = performance.now();

  observer.observe(strip, { subtree: true, childList: true, characterData: true });

  while (performance.now() - started < options.seconds * 1_000) {
    sent += 1;
    speech.emit({ kind: "partial", text: `add a test for the ${"very ".repeat(sent % 12)}end` });
    await new Promise((resolve) => setTimeout(resolve, 1_000 / options.perSecond));
  }

  observer.disconnect();

  return { changes, sent, windowMs: performance.now() - started };
}
