import type { Browser } from "playwright";

import { openClient } from "./bench-browser.ts";
import { withDataDir } from "./bench-data-dir.ts";
import type { Gate } from "./bench-gates.ts";
import { composerGates, composerNotes, type ComposerResults } from "./bench-gates-composer.ts";
import type { Note } from "./bench-notes.ts";
import type { Sizes } from "./bench-options.ts";
import { seedHistory, startZenro, type Artifacts } from "./bench-server.ts";
import { runComposer, type ComposerResult } from "./scenario-composer.ts";
import { runMention } from "./scenario-mention.ts";

export type Run = { gates: Gate[]; notes: Note[]; results: object };

/* S11: a seeded chat with every page loaded */
function typingScenario(browser: Browser, artifacts: Artifacts, sizes: Sizes) {
  return withDataDir(async (dir): Promise<ComposerResult> => {
    console.log(`bench: S11 seeding 1 chat x ${sizes.composerMessages} messages`);

    const [chat = ""] = await seedHistory(artifacts, dir, sizes.composerMessages, 1);
    const server = await startZenro(artifacts, dir);

    try {
      const client = await openClient(browser, server, chat);

      try {
        console.log("bench: S11 typing, / menu, ArrowUp recall, stash");

        return await runComposer(client, sizes.keystrokes);
      } finally {
        await client.close();
      }
    } finally {
      await server.stop();
    }
  });
}

/* S11, then S12 on its own repo */
export async function composerRun(
  browser: Browser,
  artifacts: Artifacts,
  sizes: Sizes,
): Promise<Run> {
  const composer = await typingScenario(browser, artifacts, sizes);

  console.log("bench: S12 @ files");

  const mention = await runMention(browser, artifacts, {
    files: sizes.mentionFiles,
    queries: sizes.mentionQueries,
    coldRuns: sizes.coldMentions,
  });
  const results: ComposerResults = { composer, mention };

  return { gates: composerGates(results), notes: composerNotes(results), results };
}
