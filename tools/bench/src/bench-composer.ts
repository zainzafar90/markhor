import { openClient } from "./bench-browser.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { eachEngine, firstFailure, type EngineBrowser, type PerEngine } from "./bench-engine.ts";
import type { Gate } from "./bench-gate-builders.ts";
import { composerGates, composerNotes, type ComposerResults } from "./bench-gates-composer.ts";
import type { Note } from "./bench-notes.ts";
import type { Sizes } from "./bench-options.ts";
import { seedHistory, startZenro, type Artifacts } from "./bench-server.ts";
import { runComposer, type ComposerResult } from "./scenario-composer.ts";
import { runMention, withMentionRepo } from "./scenario-mention.ts";

/* own: gates only this engine has */
export type Run = { gates: Gate[]; own: Gate[]; notes: Note[]; results: object };

/* S11: a seeded chat with every page loaded */
function typingScenario(lanes: readonly EngineBrowser[], artifacts: Artifacts, sizes: Sizes) {
  return withDataDir(async (dir): Promise<PerEngine<ComposerResult>> => {
    console.log(`bench: S11 seeding 1 chat x ${sizes.composerMessages} messages`);

    const [chat = ""] = await seedHistory(artifacts, dir, sizes.composerMessages, 1);
    const server = await startZenro(artifacts, dir);

    try {
      return await eachEngine(lanes, async (browser) => {
        const client = await openClient(browser, server, chat);

        try {
          console.log("bench: S11 typing, / menu, ArrowUp recall, stash");

          return await runComposer(client, sizes.keystrokes);
        } finally {
          await client.close();
        }
      });
    } finally {
      await server.stop();
    }
  });
}

/* S11, then S12 on its own repo */
export async function composerRun(
  lanes: readonly EngineBrowser[],
  artifacts: Artifacts,
  sizes: Sizes,
): Promise<PerEngine<Run>> {
  const typed = await typingScenario(lanes, artifacts, sizes);
  const mentionSizes = {
    files: sizes.mentionFiles,
    queries: sizes.mentionQueries,
    coldRuns: sizes.coldMentions,
  };
  const mentions = await withMentionRepo(sizes.mentionFiles, (repo) =>
    eachEngine(lanes, (browser) => {
      console.log("bench: S12 @ files");

      return runMention(browser, artifacts, mentionSizes, repo);
    }),
  );
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    const [composer, mention] = [typed.get(engine), mentions.get(engine)];

    if (!composer?.ok || !mention?.ok) {
      runs.set(engine, firstFailure([composer, mention]));
      continue;
    }

    const results: ComposerResults = { composer: composer.value, mention: mention.value };

    runs.set(engine, {
      ok: true,
      value: { gates: composerGates(results), own: [], notes: composerNotes(results), results },
    });
  }

  return runs;
}
