import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { createConversation } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import { runOf, runsFrom, type Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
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
        "markhor-server",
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
          MARKHOR_SAVE_CRASH_TRIES: String(tries),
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
      withServer(artifacts, async (server) => {
        const chat = await createConversation(server, "Editor chat", repo.dir);

        return withClient(browser, server, chat, (client) =>
          runFileEditor(client, repo, sizes.treeSamples),
        );
      }),
    );
  });
  const torn = await tornFiles(TORN_TRIES);

  return runsFrom(lanes, measured, (result) =>
    runOf(fileEditorGates(result, torn), fileEditorNotes(result, torn), result),
  );
}
