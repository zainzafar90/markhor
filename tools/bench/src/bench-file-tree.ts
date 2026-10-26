import { createConversation } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import type { Run } from "./bench-composer.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { eachEngine, firstFailure, type PerEngine } from "./bench-engine.ts";
import { withTreeRepo } from "./bench-file-tree-repo.ts";
import { fileTreeGates, fileTreeNotes } from "./bench-gates-file-tree.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { withServer } from "./bench-server.ts";
import { runFileTree, type FileTreeResult } from "./scenario-file-tree.ts";

/* S31: the Files tab on a 25,000-file repo, on each engine */
export async function fileTreeRun(context: GroupContext): Promise<PerEngine<Run>> {
  const { lanes, artifacts, sizes } = context;
  const measured = await withTreeRepo((repo) =>
    eachEngine(lanes, (browser): Promise<FileTreeResult> => {
      console.log("bench: S31 file tree");

      return withDataDir((data) =>
        withServer(
          artifacts,
          async (server) => {
            const chat = await createConversation(server, "Tree chat", repo.dir);

            return withClient(browser, server, chat, (client) =>
              runFileTree(client, repo, sizes.treeSamples),
            );
          },
          data,
        ),
      );
    }),
  );
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    const outcome = measured.get(engine);

    runs.set(
      engine,
      outcome?.ok
        ? {
            ok: true,
            value: {
              gates: fileTreeGates(outcome.value),
              own: [],
              notes: fileTreeNotes(outcome.value),
              results: outcome.value,
            },
          }
        : firstFailure([outcome]),
    );
  }

  return runs;
}
