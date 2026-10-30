import type { KeyPaint, PaintStamp } from "./page-probe.ts";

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
    markhorSteer?: SteerProbe;
  }
}

/* runs in the page; must stay self-contained */
export function installSteerProbe(): void {
  const waitMs = 10_000;
  const bench = window.markhorBench;

  if (!bench) {
    throw new Error("installProbe did not run");
  }

  /* resolves at the paint of the frame showing it */
  const rowIn = (text: string): Promise<PaintStamp & { inDom: number }> => {
    const shown = (): boolean =>
      [...document.querySelectorAll('[data-testid="steer-row"]')].some((row) =>
        (row.textContent ?? "").includes(text),
      );

    return new Promise((resolve, reject) => {
      const paint = (): void => {
        const inDom = performance.now();

        void bench.paint().then((stamp) => resolve({ ...stamp, inDom }));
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
            .then((stamp) => resolve(bench.keyPaint(start, stamp.inDom - dispatched, stamp)))
            .catch(reject);
        };

        document.addEventListener("click", onClick, true);
      });
    },
    armRow(text) {
      probe.row = rowIn(text).then(({ end }) => performance.timeOrigin + end);
    },
  };

  window.markhorSteer = probe;
}

/* in page; each must stay self-contained */
export function armSteerClick(text: string): void {
  if (!window.markhorSteer) {
    throw new Error("installSteerProbe was not called");
  }

  window.markhorSteer.armClick(text);
}

export function armSteerRow(text: string): void {
  if (!window.markhorSteer) {
    throw new Error("installSteerProbe was not called");
  }

  window.markhorSteer.armRow(text);
}

export async function steerClickResult(): Promise<KeyPaint> {
  const pending = window.markhorSteer?.click;

  if (!pending) {
    throw new Error("armSteerClick was not called");
  }

  return pending;
}

export async function steerRowResult(): Promise<number> {
  const pending = window.markhorSteer?.row;

  if (!pending) {
    throw new Error("armSteerRow was not called");
  }

  return pending;
}
