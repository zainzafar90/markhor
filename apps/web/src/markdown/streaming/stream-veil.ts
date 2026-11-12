import {
  chunksAfterChange,
  commonPrefix,
  nextEmaMs,
  VEIL_EMA_SEED_MS,
  veilFrameDue,
  veilDurationMs,
} from "./stream-veil-math.ts";
import type { TextIndex } from "./stream-veil-index.ts";
import {
  advanceLit,
  clearLit,
  relitAfterChange,
  VEIL_STEPS,
  type LitChunk,
} from "./stream-veil-paint.ts";
import { indexText, rangeOf, reindexText } from "./stream-veil-text.ts";
import { prefersReducedMotion } from "../../ui/use-reduced-motion.ts";

type Tracker = {
  index: TextIndex<Text>;
  lit: LitChunk<Range>[];
  emaMs: number;
  lastAppend: number | null;
  observing: boolean;
};

const trackers = new Set<Tracker>();

let steps: Highlight[] | null = null;

let painting = false;

let lastStep: number | null = null;

function veilSteps(): Highlight[] {
  if (steps === null) {
    steps = Array.from({ length: VEIL_STEPS }, (_, index) => {
      const highlight = new Highlight();

      CSS.highlights.set(`stream-veil-${index}`, highlight);
      return highlight;
    });
  }

  return steps;
}

function paint(now: number): void {
  if (!veilFrameDue(now, lastStep)) {
    requestAnimationFrame(paint);
    return;
  }

  lastStep = now;
  let fading = false;

  for (const tracker of trackers) {
    if (tracker.lit.length > 0) {
      tracker.lit = advanceLit<Range>(tracker.lit, now, veilSteps());
    }

    if (!tracker.observing && tracker.lit.length === 0) {
      trackers.delete(tracker);
    }

    fading ||= tracker.lit.length > 0;
  }

  painting = fading;

  if (fading) {
    requestAnimationFrame(paint);
  }
}

function startPainting(): void {
  if (!painting) {
    painting = true;
    requestAnimationFrame(paint);
  }
}

function onChange(tracker: Tracker, root: Element, records: readonly MutationRecord[]): void {
  const previousLength = tracker.index.length;
  const change = reindexText(tracker.index, root, records);

  if (change === null) {
    return;
  }

  const now = performance.now();
  const kept = change.from + commonPrefix(change.before, change.after);
  const length = tracker.index.length;
  const grew = length > previousLength;

  if (grew && tracker.lastAppend !== null) {
    tracker.emaMs = nextEmaMs(tracker.emaMs, now - tracker.lastAppend);
  }

  if (kept < previousLength || length > kept) {
    tracker.lastAppend = now;
  }

  const chunks = chunksAfterChange(
    tracker.lit.map((entry) => entry.chunk),
    kept,
    length,
    veilDurationMs(tracker.emaMs),
    now,
  );

  /* veiled from its first painted frame */
  tracker.lit = relitAfterChange<Range>(
    tracker.lit,
    chunks,
    change.from,
    (chunk) => rangeOf(tracker.index, chunk.start, chunk.end),
    veilSteps(),
  );

  if (tracker.lit.length > 0) {
    startPainting();
  }
}

export function canVeil(): boolean {
  return typeof Highlight === "function" && "highlights" in CSS;
}

/* fades appended text in; text already shown stays */
export function veilStream(root: Element): () => void {
  const tracker: Tracker = {
    index: indexText(root),
    lit: [],
    emaMs: VEIL_EMA_SEED_MS,
    lastAppend: null,
    observing: true,
  };
  const observer = new MutationObserver((records) => onChange(tracker, root, records));

  trackers.add(tracker);
  observer.observe(root, { subtree: true, childList: true, characterData: true });

  /* fades finish, unless motion was turned off */
  return () => {
    observer.disconnect();
    tracker.observing = false;

    if (prefersReducedMotion()) {
      clearLit(tracker.lit, veilSteps());
      tracker.lit = [];
    }

    if (tracker.lit.length === 0) {
      trackers.delete(tracker);
    }
  };
}
