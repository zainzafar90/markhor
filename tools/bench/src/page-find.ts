export type FindProbe = {
  lastInput: number;
  countMs: number | null;
  stepStart: number;
  stepMs: number | null;
  stepLoaded: boolean;
  touched: number;
};

declare global {
  interface Window {
    zenroFind?: FindProbe;
  }
}

/* in page: ms from the last keystroke to a painted n/total */
export function armCountInPage(expected: string): void {
  const input = document.getElementById("chat-find-input");
  const count = document.querySelector(".find-count");

  if (!(input instanceof HTMLInputElement) || count === null) {
    throw new Error("find bar is not open");
  }

  const probe: FindProbe = {
    lastInput: 0,
    countMs: null,
    stepStart: 0,
    stepMs: null,
    stepLoaded: true,
    touched: 0,
  };

  window.zenroFind = probe;
  input.addEventListener("input", () => {
    probe.lastInput = performance.now();
  });

  const observer = new MutationObserver(() => {
    const shown = count.querySelector('[aria-hidden="true"]')?.textContent ?? "";

    if (input.value !== expected || probe.lastInput === 0 || !/^\d+\/[1-9]\d*$/.test(shown)) {
      return;
    }

    observer.disconnect();
    requestAnimationFrame(() => {
      const channel = new MessageChannel();

      channel.port1.addEventListener("message", () => {
        probe.countMs = performance.now() - probe.lastInput;
      });
      channel.port1.start();
      channel.port2.postMessage(null);
    });
  });

  observer.observe(count, { subtree: true, childList: true, characterData: true });
}

/* in page: arms one step; done when a new current match paints in view */
export function armStepInPage(): void {
  const probe = window.zenroFind;
  const transcript = document.querySelector(".transcript");

  if (!probe || !transcript) {
    throw new Error("arm the count probe first");
  }

  const first = CSS.highlights.get("zenro-find-current")?.values().next().value;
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
    const value = CSS.highlights.get("zenro-find-current")?.values().next().value;
    const range = value instanceof Range ? value : null;
    const view = transcript.getBoundingClientRect();
    const rect = range?.getBoundingClientRect() ?? null;
    const inView = rect !== null && rect.top >= view.top && rect.bottom <= view.bottom;

    if (probe.stepStart === 0 || range === null || !moved(range) || !inView) {
      requestAnimationFrame(check);
      return;
    }

    const channel = new MessageChannel();

    channel.port1.addEventListener("message", () => {
      probe.stepMs = performance.now() - probe.stepStart;
      watch.disconnect();
    });
    channel.port1.start();
    channel.port2.postMessage(null);
  };

  requestAnimationFrame(check);
}
