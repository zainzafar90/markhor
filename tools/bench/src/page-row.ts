export type RowWatch = { renders: number; labelChanges: number };

declare global {
  interface Window {
    markhorRowWatch?: RowWatch;
  }
}

/* in page: message-row renders, and the time labels that changed */
export function watchRowsInPage(): void {
  const view = document.querySelector(".transcript");
  const watch: RowWatch = { renders: 0, labelChanges: 0 };

  if (!view) {
    throw new Error("no transcript");
  }

  window.markhorRowWatch = watch;
  new MutationObserver((records) => {
    for (const record of records) {
      if (record.attributeName === "data-renders") {
        watch.renders += 1;
      } else if (record.type === "characterData") {
        watch.labelChanges += 1;
      }
    }
  }).observe(view, {
    subtree: true,
    characterData: true,
    attributes: true,
    attributeFilter: ["data-renders"],
  });
}

/* in page: toggle the newest row's bookmark; ms until the strip mark follows, painted */
export async function toggleBookmarkInPage(marked: boolean): Promise<number> {
  /* the page function must carry its own selector */
  const buttons = document.querySelectorAll<HTMLButtonElement>(
    ".message-row [aria-label='Bookmark'], .message-row [aria-label='Remove bookmark']",
  );
  const button = buttons[buttons.length - 1];
  const bench = window.markhorBench;

  if (!button || !bench) {
    throw new Error("no bookmark button or bench probe");
  }

  await new Promise((resolve) => requestAnimationFrame(resolve));

  const started = performance.now();

  button.click();

  while ((document.querySelector(".timeline-mark[data-bookmark]") !== null) !== marked) {
    if (performance.now() - started > 10_000) {
      const why = document.querySelector(".message-error, .message-row-note")?.textContent;

      throw new Error(
        `bookmark mark did not follow in 10 s: ${button.title}, ${why ?? "no message"}`,
      );
    }

    await new Promise((resolve) => requestAnimationFrame(resolve));
  }

  const ms = (await bench.afterPaint()) - started;

  /* the button ignores taps until its request settles */
  while (button.hasAttribute("aria-busy")) {
    await new Promise((resolve) => requestAnimationFrame(resolve));
  }

  return ms;
}
