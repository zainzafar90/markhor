import type { KeyPaint } from "./page-composer.ts";

type SteerProbe = {
  /* steer click → the row with text painted */
  armClick(text: string): void;
  /* epoch ms when the row with text is painted */
  armRow(text: string): void;
  click: Promise<KeyPaint> | null;
  row: Promise<number> | null;
};

declare global {
  interface Window {
    zenroSteer?: SteerProbe;
  }
}

/* runs in the page; must stay self-contained */
export function installSteerProbe(): void {
  const waitMs = 10_000;
  /* resolves at the paint of the frame showing it */
  const rowIn = (text: string): Promise<{ inDom: number; frameStart: number; end: number }> => {
    const shown = (): boolean =>
      [...document.querySelectorAll('[data-testid="steer-row"]')].some((row) =>
        (row.textContent ?? "").includes(text),
      );

    return new Promise((resolve, reject) => {
      const paint = (): void => {
        const inDom = performance.now();

        requestAnimationFrame((frameStart) => {
          const channel = new MessageChannel();

          channel.port1.addEventListener("message", () =>
            resolve({ inDom, frameStart, end: performance.now() }),
          );
          channel.port1.start();
          channel.port2.postMessage(null);
        });
      };

      if (shown()) {
        paint();
        return;
      }

      const observer = new MutationObserver(() => {
        if (shown()) {
          clearTimeout(timer);
          observer.disconnect();
          paint();
        }
      });
      const timer = setTimeout(() => {
        observer.disconnect();
        reject(new Error(`no steer row for ${text}`));
      }, waitMs);

      observer.observe(document.body, { subtree: true, childList: true, characterData: true });
    });
  };
  const probe: SteerProbe = {
    click: null,
    row: null,
    armClick(text) {
      probe.click = new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error("steer click never came")), waitMs);
        const onClick = (event: MouseEvent): void => {
          const target = event.target instanceof Element ? event.target : null;

          if (!target?.closest('[data-testid="steer-button"]')) {
            return;
          }

          const start = event.timeStamp;
          const dispatched = performance.now();

          clearTimeout(timer);
          document.removeEventListener("click", onClick, true);
          rowIn(text)
            .then(({ inDom, frameStart, end }) => {
              const worked = inDom - dispatched;

              resolve({ rawMs: end - start, alignedMs: worked + (end - frameStart) });
            })
            .catch(reject);
        };

        document.addEventListener("click", onClick, true);
      });
    },
    armRow(text) {
      probe.row = rowIn(text).then(({ end }) => performance.timeOrigin + end);
    },
  };

  window.zenroSteer = probe;
}

/* in page; each must stay self-contained */
export function armSteerClick(text: string): void {
  if (!window.zenroSteer) {
    throw new Error("installSteerProbe was not called");
  }

  window.zenroSteer.armClick(text);
}

export function armSteerRow(text: string): void {
  if (!window.zenroSteer) {
    throw new Error("installSteerProbe was not called");
  }

  window.zenroSteer.armRow(text);
}

export async function steerClickResult(): Promise<KeyPaint> {
  const pending = window.zenroSteer?.click;

  if (!pending) {
    throw new Error("armSteerClick was not called");
  }

  return pending;
}

export async function steerRowResult(): Promise<number> {
  const pending = window.zenroSteer?.row;

  if (!pending) {
    throw new Error("armSteerRow was not called");
  }

  return pending;
}
