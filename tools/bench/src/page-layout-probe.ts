export type ShellReading = {
  chatPx: number;
  pane: "column" | "sheet" | "closed";
};

export type ShellBoxSample = {
  frames: number;
  changedFrames: number;
  /* longest run of back-to-back frames that moved a box */
  worstRun: number;
  /* what moved in a run's later frames */
  lateMoves: string[];
};

/* runs in the page; must stay self-contained */
export function readShell(): ShellReading {
  const main = document.querySelector(".main");
  const backdrop = document.querySelector(".right-pane .sheet-backdrop");

  if (!(main instanceof HTMLElement)) {
    throw new Error("chat column missing");
  }

  let pane: ShellReading["pane"] = "closed";

  if (backdrop instanceof HTMLElement) {
    pane = getComputedStyle(backdrop).display === "none" ? "column" : "sheet";
  }

  return { chatPx: main.offsetWidth, pane };
}

/* runs in the page; layout boxes only, transforms ignored */
export function sampleShellBoxes(sampleMs: number): Promise<ShellBoxSample> {
  const selectors = [".main", ".transcript", ".right-pane > :last-child", ".sidebar"];
  const read = (): string =>
    selectors
      .map((selector) => {
        const node = document.querySelector(selector);

        return node instanceof HTMLElement
          ? `${node.offsetLeft},${node.offsetWidth},${node.offsetHeight}`
          : "-";
      })
      .join("|");
  const sample: ShellBoxSample = { frames: 0, changedFrames: 0, worstRun: 0, lateMoves: [] };
  const end = performance.now() + sampleMs;
  let previous = read();
  let run = 0;

  return new Promise((done) => {
    const frame = (): void => {
      const now = read();

      sample.frames += 1;

      if (now === previous) {
        run = 0;
      } else {
        sample.changedFrames += 1;
        run += 1;
        sample.worstRun = Math.max(sample.worstRun, run);

        if (run > 1) {
          sample.lateMoves.push(`${innerWidth}px ${previous} -> ${now}`);
        }
      }

      previous = now;

      if (performance.now() < end) {
        requestAnimationFrame(frame);
        return;
      }

      done(sample);
    };

    requestAnimationFrame(frame);
  });
}

/* runs in the page; a DOM click, so no mouse input */
export function closePanel(): void {
  const close = document.querySelector('.right-pane [aria-label="Close session panel"]');

  if (!(close instanceof HTMLButtonElement)) {
    throw new Error("session panel close button missing");
  }

  close.click();
}

/* runs in the page: header toggle to the first frame showing it */
export function openPanelTimed(timeoutMs: number): Promise<number> {
  const toggle = document.querySelector('.pane-header [aria-label="Session panel"]');

  if (!(toggle instanceof HTMLButtonElement)) {
    throw new Error("session panel toggle missing");
  }

  const started = performance.now();

  toggle.click();

  return new Promise((done, fail) => {
    /* a task queued in that frame runs after its paint */
    const afterPaint = (): void => {
      const channel = new MessageChannel();

      channel.port1.addEventListener("message", () => done(performance.now() - started), {
        once: true,
      });
      channel.port1.start();
      channel.port2.postMessage(0);
    };

    const frame = (): void => {
      if (document.querySelector(".right-pane .session-panel")) {
        afterPaint();
      } else if (performance.now() - started > timeoutMs) {
        fail(new Error("session panel never painted"));
      } else {
        requestAnimationFrame(frame);
      }
    };

    requestAnimationFrame(frame);
  });
}
