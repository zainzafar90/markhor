/* what the next key must lead to */
export type KeyWait =
  | { kind: "render" }
  | { kind: "rows"; query: string }
  /* rows or a "no match" note for this query */
  | { kind: "answer"; query: string }
  | { kind: "value"; equals: string }
  | { kind: "changed" };

/* typed characters end their work at input */
export type KeyArm = { wait: KeyWait; endsOn: "input" | "keydown" };

/* raw: event stamp to paint; aligned: dispatch, no vsync wait */
export type KeyPaint = { rawMs: number; alignedMs: number };

declare global {
  interface Window {
    zenroKeyPaint?: Promise<KeyPaint>;
  }
}

/* runs in the page; must stay self-contained */
export function armKeyPaint({ wait, endsOn }: KeyArm): void {
  const box = document.querySelector<HTMLTextAreaElement>(".composer-input");

  if (!box) {
    throw new Error("no .composer-input");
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

  window.zenroKeyPaint = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`key wait timed out: ${wait.kind}`)), 10_000);
    const onKey = (event: KeyboardEvent): void => {
      const start = event.timeStamp;
      const dispatched = performance.now();
      const frame = (worked: number): void => {
        requestAnimationFrame((frameStart) => {
          const painted = new MessageChannel();

          painted.port1.addEventListener("message", () => {
            if (!ready()) {
              frame(worked);
              return;
            }

            const end = performance.now();

            clearTimeout(timer);
            resolve({ rawMs: end - start, alignedMs: worked + (end - frameStart) });
          });
          painted.port1.start();
          painted.port2.postMessage(null);
        });
      };

      /* window bubble runs after React's root; its flush is a microtask */
      window.addEventListener(
        endsOn,
        () => queueMicrotask(() => frame(performance.now() - dispatched)),
        { once: true },
      );
    };

    box.addEventListener("keydown", onKey, { once: true, capture: true });
  });
}

export async function keyPaintResult(): Promise<KeyPaint> {
  const pending = window.zenroKeyPaint;

  if (!pending) {
    throw new Error("armKeyPaint was not called");
  }

  return pending;
}
