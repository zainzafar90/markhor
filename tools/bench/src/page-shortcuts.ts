export const SHORTCUT_LIST = "dialog[open] .shortcut-list";

export const SHORTCUT_BUTTON = "button:has-text('Edit keyboard shortcuts')";

/* first open fetches dev modules one by one */
export const COLD_OPEN_LIMIT_MS = 30_000;

/* self-contained; runs inside the page */
export function timeShortcutsOpen(limitMs: number): Promise<number> {
  const probe = window.markhorBench;
  const button = [...document.querySelectorAll("button")].find((each) =>
    each.textContent?.includes("Edit keyboard shortcuts"),
  );

  if (probe === undefined || button === undefined) {
    return Promise.reject(new Error("the probe or the Shortcuts button is missing"));
  }

  const start = performance.now();

  return new Promise<number>((resolve, reject) => {
    const timer = setTimeout(() => {
      watch.disconnect();
      reject(new Error(`the Shortcuts page did not open in ${limitMs} ms`));
    }, limitMs);
    const watch = new MutationObserver(() => {
      if (document.querySelector("dialog[open] .shortcut-list") === null) {
        return;
      }

      watch.disconnect();
      clearTimeout(timer);
      probe.paint().then((stamp) => resolve(stamp.end - start), reject);
    });

    watch.observe(document.body, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["open"],
    });
    button.click();
  });
}
