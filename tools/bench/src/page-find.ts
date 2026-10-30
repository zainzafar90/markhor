export type FindProbe = {
  lastInput: number;
  countMs: number | null;
  /* the "12+" count of loaded rows, before the server's */
  partialMs: number | null;
  stepStart: number;
  stepMs: number | null;
  stepLoaded: boolean;
  touched: number;
};

declare global {
  interface Window {
    markhorFind?: FindProbe;
  }
}

/* in page: ms from the last keystroke to a painted n/total */
export function armCountInPage(expected: string): void {
  const input = document.getElementById("chat-find-input");
  const count = document.querySelector(".find-count");
  const bench = window.markhorBench;

  if (!(input instanceof HTMLInputElement) || count === null || !bench) {
    throw new Error("find bar is not open or no bench probe");
  }

  const probe: FindProbe = {
    lastInput: 0,
    countMs: null,
    partialMs: null,
    stepStart: 0,
    stepMs: null,
    stepLoaded: true,
    touched: 0,
  };

  window.markhorFind = probe;
  input.addEventListener("input", () => {
    probe.lastInput = performance.now();
  });

  const observer = new MutationObserver(() => {
    const shown = count.querySelector('[aria-hidden="true"]')?.textContent ?? "";

    if (/^\d+\+$/.test(shown) && probe.partialMs === null && probe.lastInput !== 0) {
      probe.partialMs = -1;
      void bench.paint().then(({ end }) => {
        probe.partialMs = end - probe.lastInput;
      });
    }

    if (input.value !== expected || probe.lastInput === 0 || !/^\d+\/[1-9]\d*$/.test(shown)) {
      return;
    }

    observer.disconnect();
    void bench.paint().then(({ end }) => {
      probe.countMs = end - probe.lastInput;
    });
  });

  observer.observe(count, { subtree: true, childList: true, characterData: true });
}

/* in page: arms one step; done when a new current match paints in view */
export function armStepInPage(): void {
  const probe = window.markhorFind;
  const bench = window.markhorBench;
  const transcript = document.querySelector(".transcript");

  if (!probe || !bench || !transcript) {
    throw new Error("arm the count probe first");
  }

  const first = CSS.highlights.get("markhor-find-current")?.values().next().value;
  const old = first instanceof Range ? first : null;
  const moved = (range: Range): boolean =>
    old === null ||
    range.startContainer !== old.startContainer ||
    range.startOffset !== old.startOffset;
  /* row mounting and virtual layout are not find's work */
  const watch = new MutationObserver((records) => {
    for (const record of records) {
      const node = record.target instanceof Element ? record.target : record.target.parentElement;
      const inRows = node?.closest(".transcript-canvas") !== null;

      if (
        record.attributeName === "data-phase" &&
        transcript.getAttribute("data-phase") !== "ready"
      ) {
        probe.stepLoaded = false;
      }

      if (
        record.attributeName === "data-renders" ||
        (inRows && (record.type === "childList" || record.attributeName === "style"))
      ) {
        continue;
      }

      probe.touched += record.addedNodes.length + record.removedNodes.length + 1;
    }
  });

  probe.stepMs = null;
  probe.stepStart = 0;
  probe.stepLoaded = true;
  probe.touched = 0;
  window.addEventListener(
    "keydown",
    () => {
      probe.stepStart = performance.now();
    },
    { capture: true, once: true },
  );
  watch.observe(document.body, {
    subtree: true,
    childList: true,
    characterData: true,
    attributes: true,
  });

  const check = (): void => {
    const value = CSS.highlights.get("markhor-find-current")?.values().next().value;
    const range = value instanceof Range ? value : null;
    const view = transcript.getBoundingClientRect();
    const rect = range?.getBoundingClientRect() ?? null;
    const inView = rect !== null && rect.top >= view.top && rect.bottom <= view.bottom;

    if (probe.stepStart === 0 || range === null || !moved(range) || !inView) {
      requestAnimationFrame(check);
      return;
    }

    void bench.afterPaint().then((end) => {
      probe.stepMs = end - probe.stepStart;
      watch.disconnect();
    });
  };

  requestAnimationFrame(check);
}
