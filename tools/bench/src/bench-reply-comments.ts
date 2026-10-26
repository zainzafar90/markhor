import { withClient } from "./bench-browser.ts";
import { runOf, runsFrom, type Run } from "./bench-composer.ts";
import { eachEngine, firstFailure, type PerEngine } from "./bench-engine.ts";
import { replyCommentGates, replyCommentNotes } from "./bench-gates-reply-comments.ts";
import { seedOf, type GroupContext } from "./bench-group-context.ts";
import { withServer } from "./bench-server.ts";
import {
  runIdleCost,
  selectionRuns,
  STREAM_SECONDS,
  streamMutations,
  trayKeys,
  type ReplyCommentsResult,
} from "./scenario-reply-comments.ts";

type Part = Pick<ReplyCommentsResult, "selection" | "idleEventMs">;

/* S24 on the 50k-block chat, then S11 with a full tray, then a stream */
export async function replyCommentsRun(context: GroupContext): Promise<PerEngine<Run>> {
  const { lanes, artifacts, sizes, live } = context;
  const history = seedOf(context, "history");
  const typing = seedOf(context, "typing");
  const selected = await withServer(
    artifacts,
    (server) =>
      eachEngine(lanes, (browser): Promise<Part> => {
        console.log("bench: S24 selection, 50k-block chat");

        return withClient(browser, server, history.ids[0] ?? null, async (client) => ({
          selection: await selectionRuns(client, sizes.selectionSamples),
          idleEventMs: await runIdleCost(client),
        }));
      }),
    history.dir,
  );
  const typed = await withServer(
    artifacts,
    (server) =>
      eachEngine(lanes, (browser) => {
        console.log("bench: S24 typing with 20 comments in the tray");

        return trayKeys(browser, server, typing.ids[0] ?? "", sizes.keystrokes);
      }),
    typing.dir,
  );
  const streamed = await eachEngine(lanes, (browser) => {
    console.log("bench: S24 selection kept through a stream");

    return streamMutations(browser, live);
  });
  const merged: PerEngine<ReplyCommentsResult> = new Map();

  for (const { engine } of lanes) {
    const [part, keys, mutations] = [selected.get(engine), typed.get(engine), streamed.get(engine)];

    merged.set(
      engine,
      part?.ok && keys?.ok && mutations?.ok
        ? {
            ok: true,
            value: {
              ...part.value,
              keys: keys.value,
              streamMutations: mutations.value,
              streamSeconds: STREAM_SECONDS,
            },
          }
        : firstFailure([part, keys, mutations]),
    );
  }

  return runsFrom(lanes, merged, (results) =>
    runOf(replyCommentGates(results), replyCommentNotes(results), results),
  );
}
