import type { KeyPaint } from "./page-probe.ts";

/* what the next key must lead to */
type KeyWait =
  | { kind: "render" }
  | { kind: "rows"; query: string }
  | { kind: "answer"; query: string }
  | { kind: "value"; equals: string }
  | { kind: "changed" };

/* typed characters end their work at input */
export type KeyArm = { wait: KeyWait; endsOn: "input" | "keydown" };

declare global {
  interface Window {
    markhorKeyPaint?: Promise<KeyPaint>;
  }
}

/* runs in the page; must stay self-contained */
export function armKeyPaint({ wait, endsOn }: KeyArm): void {
  const box = document.querySelector<HTMLTextAreaElement>(".composer-input");
  const bench = window.markhorBench;

  if (!box || !bench) {
    throw new Error("no .composer-input or bench probe");
  }

  const before = box.value;
  const ready = (): boolean => {
    const list = document.querySelector<HTMLElement>(".composer-menu [role=listbox]");
    const listQuery = (): string | undefined => list?.dataset["query"];

    switch (wait.kind) {
      case "render": {
        return true;
      }
      case "rows": {
        return listQuery() === wait.query && document.querySelector(".composer-menu-row") !== null;
      }
      case "answer": {
        return listQuery() === wait.query;
      }
      case "value": {
        return box.value === wait.equals;
      }
      case "changed": {
        return box.value !== before;
      }
    }
  };

  window.markhorKeyPaint = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`key wait timed out: ${wait.kind}`)), 10_000);
    const onKey = (event: KeyboardEvent): void => {
      const start = event.timeStamp;
      const dispatched = performance.now();
      const frame = (worked: number, doneAt: number): void => {
        void bench.paint().then((stamp) => {
          if (!ready()) {
            frame(worked, doneAt);
            return;
          }

          clearTimeout(timer);
          resolve(bench.keyPaint(start, worked, stamp, doneAt));
        });
      };

      /* window bubble runs after React's root */
      window.addEventListener(
        endsOn,
        () =>
          queueMicrotask(() => {
            const doneAt = performance.now();

            frame(doneAt - dispatched, doneAt);
          }),
        { once: true },
      );
    };

    box.addEventListener("keydown", onKey, { once: true, capture: true });
  });
}

export async function keyPaintResult(): Promise<KeyPaint> {
  const pending = window.markhorKeyPaint;

  if (!pending) {
    throw new Error("armKeyPaint was not called");
  }

  return pending;
}
