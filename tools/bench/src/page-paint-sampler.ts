export type PaintSampleOptions = {
  sampleMs: number;
  /* the newest row and Working line must be on screen */
  streaming: boolean;
  /* track the first visible row's screen position */
  anchored: boolean;
};

export type PaintSample = {
  frames: number;
  off: number;
  worst: number;
  shrinks: number;
  worstShrink: number;
  validFrames: number;
  missingFrames: number;
  overlaps: number;
  driftPx: number;
};

type Reading = { gap: number; height: number; overlap: number | null; top: number | null };

/* runs in the page: px below the view, rounded */
export function bottomGapInPage(): number {
  const view = document.querySelector(".transcript");

  return view instanceof HTMLElement
    ? Math.round(view.scrollHeight - view.clientHeight - view.scrollTop)
    : Number.NaN;
}

/* runs in the page; must stay self-contained */
export function samplePaintedFrames(options: PaintSampleOptions): Promise<PaintSample> {
  const view = document.querySelector(".transcript");

  if (!(view instanceof HTMLElement)) {
    throw new Error("transcript viewport missing");
  }

  const sample: PaintSample = {
    frames: 0,
    off: 0,
    worst: 0,
    shrinks: 0,
    worstShrink: 0,
    validFrames: 0,
    missingFrames: 0,
    overlaps: 0,
    driftPx: 0,
  };
  const box = (): DOMRect => view.getBoundingClientRect();
  const shows = (node: Element | null | undefined): node is Element => {
    const rect = node?.getBoundingClientRect();

    return (
      rect !== undefined && rect.height > 0 && rect.bottom > box().top && rect.top < box().bottom
    );
  };
  const rows = (): Element[] => [...view.querySelectorAll(".transcript-canvas > [data-block-id]")];
  const anchorRow = options.anchored ? rows().find((row) => shows(row)) : undefined;
  const anchorKey = anchorRow?.getAttribute("data-block-id") ?? null;
  const anchorTop = anchorRow ? anchorRow.getBoundingClientRect().top - box().top : 0;

  const read = (): Reading => {
    const newest = view.querySelector(".transcript-canvas")?.lastElementChild;
    const working = view.querySelector(".activity-line");
    const lastIndex = Number(view.dataset.loadedBlocks) - 1;
    const valid = newest?.getAttribute("data-index") === String(lastIndex);
    const anchor = rows().find((row) => row.getAttribute("data-block-id") === anchorKey);

    return {
      gap: view.scrollHeight - view.clientHeight - view.scrollTop,
      height: view.scrollHeight,
      overlap:
        valid && shows(newest) && shows(working)
          ? newest.getBoundingClientRect().bottom - working.getBoundingClientRect().top
          : null,
      top: anchor ? anchor.getBoundingClientRect().top - box().top : null,
    };
  };

  const settle = (reading: Reading, previous: number): void => {
    const shrink = previous - reading.height;

    sample.frames += 1;

    if (shrink > 1) {
      sample.shrinks += 1;
      sample.worstShrink = Math.max(sample.worstShrink, Math.round(shrink));
    }

    if (reading.gap > 2) {
      sample.off += 1;
      sample.worst = Math.max(sample.worst, Math.round(reading.gap));
    }

    if (options.streaming && reading.overlap === null) {
      sample.missingFrames += 1;
    } else if (options.streaming && reading.overlap !== null) {
      sample.validFrames += 1;
      sample.overlaps += reading.overlap > 1 ? 1 : 0;
    }

    if (options.anchored) {
      const drift = reading.top === null ? Infinity : Math.abs(reading.top - anchorTop);

      sample.driftPx = Math.max(sample.driftPx, Math.round(drift));
    }
  };

  /* deeper than any app node: delivered after every observer pass */
  const host = document.createElement("div");
  let tick = host;

  for (let depth = 0; depth < 400; depth += 1) {
    const child = document.createElement("div");

    tick.append(child);
    tick = child;
  }

  host.style.cssText = "position:fixed;top:0;left:0;pointer-events:none;visibility:hidden";
  tick.style.cssText = "width:1px;height:1px";
  document.body.append(host);

  const stop = new AbortController();

  /* the re-armed tick always ends a frame's loop undelivered */
  window.addEventListener(
    "error",
    (event) => {
      if (event.message.includes("ResizeObserver loop")) {
        event.preventDefault();
      }
    },
    { signal: stop.signal },
  );

  return new Promise((done) => {
    const end = performance.now() + options.sampleMs;
    let latest: Reading | null = null;
    let height = view.scrollHeight;

    const observer = new ResizeObserver(() => {
      latest = read();
      tick.style.width = tick.style.width === "1px" ? "2px" : "1px";
    });

    const frame = (): void => {
      if (latest !== null) {
        settle(latest, height);
        height = latest.height;
        latest = null;
      }

      if (performance.now() < end) {
        requestAnimationFrame(frame);
        return;
      }

      observer.disconnect();
      host.remove();
      stop.abort();
      done(sample);
    };

    observer.observe(tick);
    requestAnimationFrame(frame);
  });
}
