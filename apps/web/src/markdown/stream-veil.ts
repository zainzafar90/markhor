import {
  chunksAfterChange,
  nextEmaMs,
  stepChunks,
  VEIL_EMA_SEED_MS,
  veilDurationMs,
  veilStep,
  type VeilChunk,
} from "./stream-veil-math.ts";
import { flatText, rangeOf } from "./stream-veil-text.ts";

/* matches the ::highlight(stream-veil-N) rules */
const STEPS = 8;

type Tracker = {
  text: string;
  chunks: VeilChunk[];
  /* by chunk start: steps copy the chunks */
  ranges: Map<number, Range>;
  emaMs: number;
  lastAppend: number | null;
  observing: boolean;
};

const trackers = new Set<Tracker>();

let steps: Highlight[] | null = null;

let lastFrame: number | null = null;

function veilSteps(): Highlight[] {
  if (steps === null) {
    steps = Array.from({ length: STEPS }, (_, index) => {
      const highlight = new Highlight();

      CSS.highlights.set(`stream-veil-${index}`, highlight);
      return highlight;
    });
  }

  return steps;
}

function paint(now: number): void {
  const elapsed = lastFrame === null ? 0 : now - lastFrame;
  const shown = veilSteps();

  lastFrame = now;
  shown.forEach((highlight) => highlight.clear());

  for (const tracker of trackers) {
    tracker.chunks = stepChunks(tracker.chunks, elapsed);

    if (!tracker.observing && tracker.chunks.length === 0) {
      trackers.delete(tracker);
    }

    for (const chunk of tracker.chunks) {
      const range = tracker.ranges.get(chunk.start);

      if (range) {
        shown[veilStep(chunk.progress, STEPS)]?.add(range);
      }
    }
  }

  if ([...trackers].some((tracker) => tracker.chunks.length > 0)) {
    requestAnimationFrame(paint);
  } else {
    lastFrame = null;
  }
}

function startPainting(): void {
  if (lastFrame === null) {
    lastFrame = performance.now();
    requestAnimationFrame(paint);
  }
}

function onChange(tracker: Tracker, root: Element): void {
  const flat = flatText(root);
  const now = performance.now();

  if (flat.text === tracker.text) {
    return;
  }

  if (flat.text.length > tracker.text.length && tracker.lastAppend !== null) {
    tracker.emaMs = nextEmaMs(tracker.emaMs, now - tracker.lastAppend);
  }

  tracker.lastAppend = now;
  tracker.chunks = chunksAfterChange(
    tracker.chunks,
    tracker.text,
    flat.text,
    veilDurationMs(tracker.emaMs),
  );
  tracker.text = flat.text;
  tracker.ranges = new Map();

  for (const chunk of tracker.chunks) {
    const range = rangeOf(flat, chunk.start, chunk.end);

    if (range) {
      tracker.ranges.set(chunk.start, range);
      /* veiled from its first painted frame */
      veilSteps()[veilStep(chunk.progress, STEPS)]?.add(range);
    }
  }

  startPainting();
}

export function canVeil(): boolean {
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  return !reduced && typeof Highlight === "function" && "highlights" in CSS;
}

/* fades appended text in; text already shown stays */
export function veilStream(root: Element): () => void {
  const tracker: Tracker = {
    text: flatText(root).text,
    chunks: [],
    ranges: new Map(),
    emaMs: VEIL_EMA_SEED_MS,
    lastAppend: null,
    observing: true,
  };
  const observer = new MutationObserver(() => onChange(tracker, root));

  trackers.add(tracker);
  observer.observe(root, { subtree: true, childList: true, characterData: true });

  /* the last chunks finish fading */
  return () => {
    observer.disconnect();
    tracker.observing = false;

    if (tracker.chunks.length === 0) {
      trackers.delete(tracker);
    }
  };
}
