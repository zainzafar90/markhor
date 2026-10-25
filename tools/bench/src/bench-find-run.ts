import type { Browser } from "playwright";

import type { BenchClient } from "./bench-browser.ts";
import type { Results } from "./bench-gates.ts";
import type { Sizes } from "./bench-options.ts";
import type { ZenroServer } from "./bench-server.ts";
import { HIGHLIGHT_QUERY, runFind, typeQuery } from "./scenario-find.ts";
import { runScroll } from "./scenario-scroll.ts";
import { runStrip } from "./scenario-strip.ts";

/* S13 and S14 on the seeded 50k-message chat */
export async function findScenarios(
  browser: Browser,
  server: ZenroServer,
  client: BenchClient,
  conversationId: string,
  sizes: Sizes,
): Promise<Pick<Results, "find" | "findScroll" | "strip">> {
  console.log("bench: S13 find in the 50k chat");
  const find = await runFind(client, conversationId, sizes.findSamples);

  console.log("bench: S13 scroll with highlights on");
  await typeQuery(client, HIGHLIGHT_QUERY);
  const findScroll = await runScroll(
    client,
    conversationId,
    sizes.scrollBlocks,
    sizes.scrollSeconds,
  );

  console.log("bench: S14 timeline strip");
  const strip = await runStrip(browser, server, conversationId, sizes.stripRuns);

  return { find, findScroll, strip };
}
