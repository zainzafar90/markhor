import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { createConversation } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import type { Run } from "./bench-composer.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { eachEngine, firstFailure, type PerEngine } from "./bench-engine.ts";
import { withEditorRepo } from "./bench-file-editor-repo.ts";
import { fileEditorGates, fileEditorNotes, type TornResult } from "./bench-gates-file-editor.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { withServer } from "./bench-server.ts";
import { runFileEditor, type FileEditorResult } from "./scenario-file-editor.ts";

const run = promisify(execFile);
const TORN_TRIES = 1_000;
const TORN_TIMEOUT_MS = 900_000;

/* kill -9 a child saving in a loop */
async function tornFiles(tries: number): Promise<TornResult> {
  try {
    await run(
      "cargo",
      [
        "test",
        "-p",
        "zenro-server",
        "--lib",
        "files::save::crash_tests::kill_nine",
        "--",
        "--exact",
      ],
      {
        timeout: TORN_TIMEOUT_MS,
        env: {
          ...process.env,
          CARGO_PROFILE_DEV_DEBUG: "0",
          CARGO_INCREMENTAL: "0",
          ZENRO_SAVE_CRASH_TRIES: String(tries),
        },
      },
    );

    return { tries, torn: 0, passed: true };
  } catch (error) {
    console.log("bench: S32 crash loop failed", error instanceof Error ? error.message : error);

    return { tries, torn: 1, passed: false };
  }
}

export async function fileEditorRun(context: GroupContext): Promise<PerEngine<Run>> {
  const { lanes, artifacts, sizes } = context;
  const measured = await eachEngine(lanes, (browser): Promise<FileEditorResult> => {
    console.log("bench: S32 file editor");

    /* each engine edits its own copy of the files */
    return withEditorRepo((repo) =>
      withDataDir((data) =>
        withServer(
          artifacts,
          async (server) => {
            const chat = await createConversation(server, "Editor chat", repo.dir);

            return withClient(browser, server, chat, (client) =>
              runFileEditor(client, repo, sizes.treeSamples),
            );
          },
          data,
        ),
      ),
    );
  });
  const torn = await tornFiles(TORN_TRIES);
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    const outcome = measured.get(engine);

    runs.set(
      engine,
      outcome?.ok
        ? {
            ok: true,
            value: {
              gates: fileEditorGates(outcome.value, torn),
              own: [],
              notes: fileEditorNotes(outcome.value, torn),
              results: outcome.value,
            },
          }
        : firstFailure([outcome]),
    );
  }

  return runs;
}
