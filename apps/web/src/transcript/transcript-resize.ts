type HeightEntry = { target: object; contentRect: { height: number } };

export function transcriptHeightChanged(
  heights: WeakMap<object, number>,
  entries: readonly HeightEntry[],
): boolean {
  let changed = false;

  for (const entry of entries) {
    changed ||= heights.get(entry.target) !== entry.contentRect.height;
    heights.set(entry.target, entry.contentRect.height);
  }

  return changed;
}

export function observeTranscriptHeights(
  content: Element,
  viewport: Element,
  onChange: () => void,
): () => void {
  const heights = new WeakMap<object, number>();
  const observer = new ResizeObserver((entries) => {
    if (transcriptHeightChanged(heights, entries)) {
      onChange();
    }
  });

  observer.observe(content);
  observer.observe(viewport);

  return () => observer.disconnect();
}
