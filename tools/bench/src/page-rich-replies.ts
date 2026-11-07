/* runs in the page: no outer values */

export type DrawRecord = {
  appeared: number;
  started: number | null;
  done: number | null;
  state: string;
  reason: string;
};

export type FormulaTimes = { started: number | null; finished: number | null; found: number };

type RichProbe = { draws: Map<Element, DrawRecord>; formulas: FormulaTimes; stop(): void };

declare global {
  interface Window {
    markhorRich?: RichProbe;
  }
}

export function watchRichBlocks(wanted: number): void {
  window.markhorRich?.stop();

  const draws = new Map<Element, DrawRecord>();
  const formulas: FormulaTimes = { started: null, finished: null, found: 0 };

  const note = (figure: Element): void => {
    const finished = ["drawn", "failed"];
    const state = figure.getAttribute("data-diagram") ?? "";
    const record = draws.get(figure) ?? {
      appeared: performance.now(),
      started: null,
      done: null,
      state,
      reason: "",
    };

    record.state = state;
    record.started = record.started ?? (state === "drawing" ? performance.now() : null);
    record.reason = figure.querySelector(".rich-diagram-note")?.textContent ?? record.reason;
    record.done = record.done ?? (finished.includes(state) ? performance.now() : null);
    draws.set(figure, record);
  };

  const scanFormulas = (): void => {
    const math = document.querySelectorAll("math").length;
    const shown = math + document.querySelectorAll(".md-inline-code").length;

    formulas.found = math;
    formulas.started ??= shown >= wanted ? performance.now() : null;
    formulas.finished ??= math >= wanted ? performance.now() : null;
  };

  const observer = new MutationObserver(() => {
    document.querySelectorAll("figure[data-diagram]").forEach(note);
    scanFormulas();
  });

  observer.observe(document.body, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ["data-diagram"],
  });
  window.markhorRich = { draws, formulas, stop: () => observer.disconnect() };
}

export function readFormulaTimes(): FormulaTimes | null {
  return window.markhorRich?.formulas ?? null;
}

export type ScrollThrough = {
  durations: number[];
  failed: number;
  stuck: number;
  reasons: string[];
};

export async function scrollThroughDiagrams(args: {
  settleMs: number;
  maxStepMs: number;
}): Promise<ScrollThrough> {
  const transcript = document.querySelector<HTMLElement>(".transcript");

  if (!transcript || !window.markhorRich) {
    throw new Error("the transcript or the probe is missing");
  }

  const drawingNow = (): number =>
    transcript.querySelectorAll('figure[data-diagram="drawing"]').length;

  transcript.scrollTop = transcript.scrollHeight;
  await new Promise((resolve) => setTimeout(resolve, args.settleMs));

  while (transcript.scrollTop > 0) {
    transcript.scrollTop = Math.max(0, transcript.scrollTop - transcript.clientHeight * 0.85);

    const until = performance.now() + args.maxStepMs;
    let quiet = 0;

    await new Promise((resolve) => setTimeout(resolve, 80));

    while (performance.now() < until && quiet < args.settleMs) {
      await new Promise((resolve) => setTimeout(resolve, 50));
      quiet = drawingNow() === 0 ? quiet + 50 : 0;
    }
  }

  const records = [...window.markhorRich.draws.values()].toSorted(
    (a, b) => a.appeared - b.appeared,
  );
  const finished = records.filter((record) => record.done !== null);
  const drawn = finished.filter((record) => record.started !== null);

  return {
    durations: drawn.map((record) => (record.done ?? 0) - (record.started ?? 0)),
    reasons: records.filter((record) => record.state === "failed").map((record) => record.reason),
    failed: records.filter((record) => record.state === "failed").length,
    stuck: records.filter((record) => record.started !== null && record.done === null).length,
  };
}

export function readDiagramRenders(): number[] {
  return [...document.querySelectorAll("figure[data-diagram]")].map((figure) =>
    Number(figure.getAttribute("data-renders") ?? 0),
  );
}

export function countChips(): number {
  return document.querySelectorAll(".rich-image-chip").length;
}
