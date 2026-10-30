import type { KeyPaint } from "./page-probe.ts";

declare global {
  interface Window {
    markhorEditorPaint?: Promise<KeyPaint>;
    markhorEditorTimers?: number;
  }
}

export type EditorArm = { kind: "open" } | { kind: "key" };

/* runs in the page; must stay self-contained */
export function armEditorPaint(arm: EditorArm): void {
  const bench = window.markhorBench;

  if (!bench) {
    throw new Error("no bench probe");
  }

  const before = document.querySelector<HTMLTextAreaElement>(".fe-input")?.value ?? "";
  const ready = (): boolean => {
    const box = document.querySelector<HTMLTextAreaElement>(".fe-input");

    return arm.kind === "open" ? box !== null : box !== null && box.value !== before;
  };
  const trigger = arm.kind === "open" ? "click" : "keydown";
  const ends = arm.kind === "open" ? "click" : "input";

  window.markhorEditorPaint = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`editor wait timed out: ${arm.kind}`)), 15_000);
    const onStart = (event: Event): void => {
      const start = event.timeStamp;
      const dispatched = performance.now();
      const frame = (worked: number): void => {
        void bench.paint().then((stamp) => {
          if (!ready()) {
            frame(worked);

            return;
          }

          clearTimeout(timer);
          resolve(bench.keyPaint(start, worked, stamp));
        });
      };

      /* window bubble runs after React's root */
      window.addEventListener(
        ends,
        () => queueMicrotask(() => frame(performance.now() - dispatched)),
        {
          once: true,
        },
      );
    };

    document.addEventListener(trigger, onStart, { once: true, capture: true });
  });
}

export function editorPaintResult(): Promise<KeyPaint> {
  const pending = window.markhorEditorPaint;

  if (!pending) {
    return Promise.reject(new Error("no editor paint armed"));
  }

  return pending;
}

/* init script: counts editor timers */
export function watchEditorTimers(): void {
  window.markhorEditorTimers = 0;

  for (const name of ["setTimeout", "setInterval"]) {
    const native: unknown = Reflect.get(window, name);

    if (typeof native === "function") {
      Reflect.set(window, name, (...args: unknown[]): unknown => {
        if (new Error().stack?.includes("file-editor")) {
          window.markhorEditorTimers = (window.markhorEditorTimers ?? 0) + 1;
        }

        return Reflect.apply(native, window, args);
      });
    }
  }
}

export function lastSaveMs(): number | null {
  const saves = performance
    .getEntriesByType("resource")
    .filter(
      (entry): entry is PerformanceResourceTiming =>
        entry instanceof PerformanceResourceTiming &&
        /\/conversations\/[^/]+\/file$/.test(new URL(entry.name).pathname) &&
        entry.initiatorType === "fetch",
    );
  const last = saves.at(-1);

  return last ? last.responseEnd - last.requestStart : null;
}
