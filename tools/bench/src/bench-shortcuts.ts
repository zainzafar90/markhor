import { readChunkSizes } from "./bench-chunk-read.ts";
import { runOf, runsFrom, type Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { SHORTCUT_PAGE_MARKERS, shortcutsGates, shortcutsNotes } from "./bench-gates-shortcuts.ts";
import { readIsolation } from "./bench-lazy-isolation.ts";
import { withMockApp, withMockPage, type WebGroupContext } from "./bench-web-only.ts";
import { runShortcutLookup } from "./scenario-shortcuts-lookup.ts";
import { runShortcutsPage } from "./scenario-shortcuts.ts";

const BATCHES_FULL = 400;
const BATCHES_QUICK = 150;
const OPENS_FULL = 20;
const OPENS_QUICK = 8;

/* S54: the key lookup and the lazy Shortcuts page, on the mock app */
export async function shortcutsRun({
  lanes,
  webDir,
  quick,
}: WebGroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S54 shortcuts, keydown lookup with 40 bindings and the lazy page");

  const lookup = runShortcutLookup(quick ? BATCHES_QUICK : BATCHES_FULL);
  const chunks = await readChunkSizes("shortcut-page", webDir);
  const isolation = await readIsolation("shortcut-page", webDir, SHORTCUT_PAGE_MARKERS);
  const opens = quick ? OPENS_QUICK : OPENS_FULL;
  const measured = await withMockApp((origin) =>
    eachEngine(lanes, (browser) =>
      withMockPage(browser, origin, (page) => runShortcutsPage(page, opens)),
    ),
  );

  return runsFrom(lanes, measured, (page) => {
    const result = { lookup, page, chunks, isolation };

    return runOf(shortcutsGates(result), shortcutsNotes(result), result);
  });
}
