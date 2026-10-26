import { withClient } from "./bench-browser.ts";
import {
  eachEngine,
  firstFailure,
  sameForEveryEngine,
  type EngineBrowser,
  type PerEngine,
} from "./bench-engine.ts";
import type { Gate } from "./bench-gate-builders.ts";
import { composerGates, composerNotes, type ComposerResults } from "./bench-gates-composer.ts";
import { seedOf, type GroupContext } from "./bench-group-context.ts";
import type { Note } from "./bench-notes.ts";
import { withServer, type ZenroServer } from "./bench-server.ts";
import { runComposer, type ComposerResult } from "./scenario-composer.ts";
import { runMention, withMentionRepo } from "./scenario-mention.ts";

/* own: gates only this engine has */
export type Run = { gates: Gate[]; own: Gate[]; notes: Note[]; results: object };

/* a run with no engine-only gates */
export function runOf(gates: Gate[], notes: Note[], results: object): Run {
  return { gates, own: [], notes, results };
}

export type ServerGroup = (context: GroupContext) => Promise<PerEngine<Run>>;

/* talks to the server only, so one run stands for every engine */
export function serverGroup<Result extends object>(
  label: string,
  measure: (context: GroupContext) => Promise<Result>,
  gates: (result: Result) => Gate[],
  notes: (result: Result) => Note[],
): ServerGroup {
  return async (context) => {
    console.log(`bench: ${label}`);

    const result = await measure(context);

    return sameForEveryEngine(context.lanes, runOf(gates(result), notes(result), result));
  };
}

/* each engine's measurement built into a run; a failure stays that engine's */
export function runsFrom<T>(
  lanes: readonly EngineBrowser[],
  measured: PerEngine<T>,
  build: (value: T) => Run,
): PerEngine<Run> {
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    const outcome = measured.get(engine);

    runs.set(
      engine,
      outcome?.ok ? { ok: true, value: build(outcome.value) } : firstFailure([outcome]),
    );
  }

  return runs;
}

/* S11: a seeded chat with every page loaded */
function typingScenario(context: GroupContext): Promise<PerEngine<ComposerResult>> {
  const { dir, ids } = seedOf(context, "typing");
  const typing = (server: ZenroServer) =>
    eachEngine(context.lanes, (browser) =>
      withClient(browser, server, ids[0] ?? null, (client) => {
        console.log("bench: S11 typing, / menu, ArrowUp recall, stash");

        return runComposer(client, context.sizes.keystrokes);
      }),
    );

  return withServer(context.artifacts, typing, dir);
}

/* S11, then S12 on its own repo */
export async function composerRun(context: GroupContext): Promise<PerEngine<Run>> {
  const { lanes, artifacts, sizes } = context;
  const typed = await typingScenario(context);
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
