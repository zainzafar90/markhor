import { execFile } from "node:child_process";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { promisify } from "node:util";

import { call } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { REPO_ROOT } from "./bench-entry.ts";
import { seedHistory, withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import type { ShareSizes } from "./bench-sizes-share.ts";
import { timed } from "./bench-stats.ts";

const run = promisify(execFile);
const REDACT_TIMING = /SHARE_REDACT_MS (\d+(?:\.\d+)?)/;

export type ShareResult = {
  previewTurns: number;
  previewMs: number[];
  exportBlocks: number;
  exportMs: number[];
  exportBytes: number;
  storedBytes: number;
  redactMs: number;
};

function shareBody(preview: boolean): Record<string, unknown> {
  return {
    format: "markdown",
    include: { tools: true, tool_output: false, thinking: false, images: false, bookmarks: false },
    utc_offset_minutes: 0,
    preview,
  };
}

function markdownBytes(reply: unknown): number {
  const body = typeof reply === "object" && reply !== null && "body" in reply ? reply.body : null;

  if (
    typeof body === "object" &&
    body !== null &&
    "text" in body &&
    typeof body.text === "string"
  ) {
    return Buffer.byteLength(body.text);
  }

  throw new Error(`share reply has no Markdown text: ${JSON.stringify(reply).slice(0, 200)}`);
}

function shareOnce(server: ZenroServer, chat: string, preview: boolean): Promise<unknown> {
  return call(server, "POST", `/v1/conversations/${chat}/share`, shareBody(preview));
}

/* the text the chat holds, to judge the export's overhead against */
function storedTextBytes(dataDir: string): number {
  const db = new DatabaseSync(join(dataDir, "zenro.sqlite3"));

  try {
    const row = db
      .prepare(
        `SELECT COALESCE(SUM(LENGTH(CAST(text AS BLOB))), 0) AS bytes FROM blocks
         WHERE kind IN ('user_text', 'assistant_text')`,
      )
      .get();

    return Number(row?.bytes ?? 0);
  } finally {
    db.close();
  }
}

async function previewSamples(artifacts: Artifacts, sizes: ShareSizes): Promise<number[]> {
  return withDataDir(async (data) => {
    const [chat = ""] = await seedHistory(artifacts, data, sizes.previewTurns * 2, 1);

    return withServer(
      artifacts,
      async (server) => {
        await shareOnce(server, chat, true);

        const samples: number[] = [];

        for (let sample = 0; sample < sizes.previewSamples; sample += 1) {
          samples.push(await timed(() => shareOnce(server, chat, true)));
        }

        return samples;
      },
      data,
    );
  });
}

async function exportSamples(
  artifacts: Artifacts,
  sizes: ShareSizes,
): Promise<Pick<ShareResult, "exportMs" | "exportBytes" | "storedBytes">> {
  return withDataDir(async (data) => {
    const [chat = ""] = await seedHistory(artifacts, data, sizes.exportBlocks, 1);
    const storedBytes = storedTextBytes(data);

    return withServer(
      artifacts,
      async (server) => {
        const exportMs: number[] = [];
        let exportBytes = 0;

        for (let sample = 0; sample < sizes.exportSamples; sample += 1) {
          exportMs.push(
            await timed(async () => {
              exportBytes = markdownBytes(await shareOnce(server, chat, false));
            }),
          );
        }

        return { exportMs, exportBytes, storedBytes };
      },
      data,
    );
  });
}

/* 1 MiB through the redaction step, timed by the release unit test */
async function redactMs(): Promise<number> {
  const { stdout } = await run(
    "cargo",
    [
      "test",
      "--release",
      "-p",
      "zenro-server",
      "--lib",
      "share::redact::tests::redacting_one_mebibyte_prints_its_time",
      "--",
      "--ignored",
      "--nocapture",
    ],
    { cwd: REPO_ROOT, timeout: 1_200_000 },
  );
  const found = REDACT_TIMING.exec(stdout)?.[1];

  if (found === undefined) {
    throw new Error(`the redaction timing test printed no time: ${stdout.slice(-300)}`);
  }

  return Number(found);
}

export async function runShare(artifacts: Artifacts, sizes: ShareSizes): Promise<ShareResult> {
  const previewMs = await previewSamples(artifacts, sizes);
  const exported = await exportSamples(artifacts, sizes);

  return {
    previewTurns: sizes.previewTurns,
    previewMs,
    exportBlocks: sizes.exportBlocks,
    ...exported,
    redactMs: await redactMs(),
  };
}
