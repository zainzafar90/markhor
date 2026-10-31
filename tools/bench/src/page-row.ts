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
  const rows = document.querySelectorAll<HTMLElement>(".message-row");
  const row = rows[rows.length - 1];
  const bench = window.markhorBench;

  if (!row || !bench) {
    throw new Error("no message row or bench probe");
  }

  /* a closing menu ignores picks; its row would match */
  while (document.querySelector(".menu[data-closing]")) {
    await new Promise((resolve) => requestAnimationFrame(resolve));
  }

  row.querySelector<HTMLButtonElement>("[aria-label='More message actions']")?.click();

  const wanted = marked ? "Bookmark" : "Remove bookmark";
  const asked = performance.now();
  let button: HTMLButtonElement | null = null;

  while (!button && performance.now() - asked < 2_000) {
    await new Promise((resolve) => requestAnimationFrame(resolve));
    button =
      [...document.querySelectorAll<HTMLButtonElement>("[role^='menuitem']")].find(
        (item) =>
          item.textContent?.trim() === wanted && item.getAttribute("aria-disabled") !== "true",
      ) ?? null;
  }

  if (!button) {
    throw new Error("no bookmark control");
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

  return (await bench.afterPaint()) - started;
}
