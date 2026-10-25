export type RowWatch = { renders: number; labelChanges: number };

declare global {
  interface Window {
    zenroRowWatch?: RowWatch;
  }
}

/* in page: message-row renders, and the time labels that changed */
export function watchRowsInPage(): void {
  const view = document.querySelector(".transcript");
  const watch: RowWatch = { renders: 0, labelChanges: 0 };

  if (!view) {
    throw new Error("no transcript");
  }

  window.zenroRowWatch = watch;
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

const BOOKMARK_BUTTONS =
  ".message-row [aria-label='Bookmark'], .message-row [aria-label='Remove bookmark']";

/* in page: toggle the newest row's bookmark; ms until the strip mark follows, painted */
export async function toggleBookmarkInPage(marked: boolean): Promise<number> {
  const buttons = document.querySelectorAll<HTMLButtonElement>(BOOKMARK_BUTTONS);
  const button = buttons[buttons.length - 1];
  const bench = window.zenroBench;

  if (!button || !bench) {
    throw new Error("no bookmark button or bench probe");
  }

  await new Promise((resolve) => requestAnimationFrame(resolve));

  const started = performance.now();

  button.click();

  while ((document.querySelector(".timeline-mark[data-bookmark]") !== null) !== marked) {
    await new Promise((resolve) => requestAnimationFrame(resolve));
  }

  return (await bench.afterPaint()) - started;
}
