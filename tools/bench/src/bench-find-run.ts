import type { Browser } from "playwright";

import type { BenchClient } from "./bench-browser.ts";
import type { Results } from "./bench-gates.ts";
import type { Sizes } from "./bench-options.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { HIGHLIGHT_QUERY, runFind, typeQuery } from "./scenario-find.ts";
import { runFindStream } from "./scenario-find-stream.ts";
import { runScroll } from "./scenario-scroll.ts";
import { runStrip } from "./scenario-strip.ts";

/* S13 and S14; the stream runs in a fresh chat */
export async function findScenarios(
  browser: Browser,
  server: MarkhorServer,
  client: BenchClient,
  conversationId: string,
  sizes: Sizes,
): Promise<Pick<Results, "find" | "findScroll" | "strip" | "findStream">> {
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

  console.log("bench: S13/S14 streaming with find open and the strip shown");
  const findStream = await runFindStream(browser, server, sizes.findStreamSeconds);

  return { find, findScroll, strip, findStream };
}
