import { fileURLToPath } from "node:url";
import { build } from "vite";

import { quoteBrowserTest } from "../../markdown/reply-comment/reply-comment-range.browser.mjs";
import { selectionBrowserTest } from "./pr-selection.browser.mjs";

export async function reviewBrowserTests(page) {
  const root = fileURLToPath(new URL("../../../", import.meta.url)).replace(/\/$/, "");
  const entry = `${root}/review-browser-fixture`;
  const output = await build({
    configFile: false,
    root,
    logLevel: "error",
    plugins: [
      {
        name: "review-browser-fixture",
        resolveId(id) {
          if (id === entry) {
            return id;
          }
        },
        load(id) {
          if (id !== entry) {
            return;
          }

          return `import { holdHandlers } from "${root}/src/pull-requests/thread/pr-line-press.ts";
import { quoteFromRange } from "${root}/src/markdown/reply-comment/reply-comment-quote.ts";
import temml from "${root}/node_modules/temml/dist/temml.mjs";
globalThis.reviewFixture = { holdHandlers, quoteFromRange, temml };`;
        },
      },
    ],
    build: {
      write: false,
      minify: true,
      lib: { entry, name: "ReviewFixture", formats: ["iife"] },
    },
  });
  const bundle = (Array.isArray(output) ? output[0] : output).output[0].code;

  await page.setContent("<!doctype html><html><body></body></html>");
  await page.addScriptTag({ content: bundle });

  return { selection: await selectionBrowserTest(page), formula: await quoteBrowserTest(page) };
}
