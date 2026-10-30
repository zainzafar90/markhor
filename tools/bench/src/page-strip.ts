export type StripPaint = { readyAt: number; stripAt: number };

export type StripShape = { nodes: number; marks: number; minPitchPx: number; renders: number };

declare global {
  interface Window {
    markhorStrip?: Partial<StripPaint>;
  }
}

/* init script: chat ready, then the first painted mark */
export function installStripProbe(): void {
  const seen: Partial<StripPaint> = {};
  const bench = window.markhorBench;

  if (!bench) {
    throw new Error("installProbe must run first");
  }

  const observer = new MutationObserver(() => {
    const now = performance.now();

    if (seen.readyAt === undefined) {
      const ready = document.querySelector('.transcript[data-phase="ready"] .transcript-row');

      seen.readyAt = ready === null ? undefined : now;
    }

    if (
      seen.readyAt === undefined ||
      !document.querySelector(".timeline-strip[data-shown] .timeline-mark")
    ) {
      return;
    }

    observer.disconnect();
    void bench.paint().then(({ end }) => {
      seen.stripAt = end;
    });
  });

  window.markhorStrip = seen;
  observer.observe(document, { subtree: true, childList: true, attributes: true });
}

/* in page: B15 shape of the strip */
export function stripShapeInPage(): StripShape {
  const strip = document.querySelector<HTMLElement>(".timeline-strip");

  if (!strip) {
    throw new Error("no timeline strip");
  }

  const tops = [...strip.querySelectorAll(".timeline-mark")].map(
    (mark) => mark.getBoundingClientRect().top,
  );
  const pitches = tops.slice(1).map((top, index) => top - (tops[index] ?? top));

  return {
    nodes: strip.querySelectorAll("*").length + 1,
    marks: tops.length,
    minPitchPx: pitches.length === 0 ? 0 : Math.min(...pitches),
    renders: Number(strip.dataset["renders"] ?? Number.NaN),
  };
}

export type StripWatch = { renders: number; markChanges: number };

declare global {
  interface Window {
    markhorStripWatch?: StripWatch;
  }
}

/* in page: renders, and renders that changed a mark */
export function watchStripInPage(): void {
  const strip = document.querySelector(".timeline-strip");
  const watch: StripWatch = { renders: 0, markChanges: 0 };

  if (!strip) {
    throw new Error("no timeline strip");
  }

  window.markhorStripWatch = watch;
  new MutationObserver((records) => {
    const names = records.map((record) => record.attributeName);

    watch.renders += names.filter((name) => name === "data-renders").length;
    watch.markChanges += names.some((name) => name !== "data-renders") ? 1 : 0;
  }).observe(strip, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ["data-renders", "aria-current", "data-hit", "aria-label"],
  });
}

export type MarkClick = { ms: number; loaded: boolean };

/* in page: frame-aligned click; ms until the focused turn paints */
export async function clickMarkInPage(index: number): Promise<MarkClick> {
  const marks = document.querySelectorAll<HTMLButtonElement>(".timeline-mark");
  const mark = marks[index < 0 ? marks.length + index : index];
  const transcript = document.querySelector(".transcript");
  const bench = window.markhorBench;

  if (!mark || !transcript || !bench) {
    throw new Error(`no timeline mark ${index} or bench probe`);
  }

  let loaded = true;
  const watch = new MutationObserver(() => {
    loaded &&= transcript.getAttribute("data-phase") === "ready";
  });
  const focused = (): boolean => {
    const row = document.querySelector(".transcript-row[data-focused]");
    const rect = row?.getBoundingClientRect();
    const view = transcript.getBoundingClientRect();

    return rect !== undefined && rect.bottom > view.top && rect.top < view.bottom;
  };

  watch.observe(transcript, { attributes: true, attributeFilter: ["data-phase"] });
  await new Promise((resolve) => requestAnimationFrame(resolve));

  const started = performance.now();

  mark.click();

  while (!focused()) {
    await new Promise((resolve) => requestAnimationFrame(resolve));
  }

  const end = await bench.afterPaint();

  watch.disconnect();

  return { ms: end - started, loaded };
}
