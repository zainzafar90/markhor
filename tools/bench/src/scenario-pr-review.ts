import { rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { call } from "./bench-api.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { repeat, sleep, timed } from "./bench-stats.ts";
import { HEAD, type FakeGh } from "./scenario-prs-data.ts";
import { callCount } from "./scenario-prs.ts";
import { countLines, withFakeGhServer } from "./scenario-prs-server.ts";

const LATENCY_S = "0.3";
const PR = 7;
const DRAFT_PUTS = 40;

export type PrReviewSizes = { reads: number; idleSeconds: number };

export type PrReviewResult = {
  postToShownMs: number[];
  writeCalls: number;
  writeOnlyMs: number[];
  draftPutMs: number[];
  idleCalls: number;
  idleSeconds: number;
};

type Get = (method: string, tail: string, body?: Record<string, unknown>) => Promise<unknown>;

function commentBody(at: number): Record<string, unknown> {
  return { number: PR, head: HEAD, write: { kind: "comment", body: `Looks good ${at}.` } };
}

function writeCount(gh: FakeGh): Promise<number> {
  return countLines(join(gh.state, "writes.log"));
}

/* the click to the refreshed conversation, both through the 300 ms gh */
async function postToShown(
  gh: FakeGh,
  get: Get,
  reads: number,
): Promise<{ samples: number[]; writeOnly: number[]; writes: number }> {
  await writeFile(join(gh.state, "latency"), LATENCY_S);

  const before = await writeCount(gh);
  const writeOnly: number[] = [];
  const samples = await repeat(reads, (at) =>
    timed(async () => {
      writeOnly.push(await timed(() => get("POST", "/write", commentBody(at))));
      await get("GET", `/${PR}`);
    }),
  );
  const writes = (await writeCount(gh)) - before;

  await rm(join(gh.state, "latency"));

  return { samples, writeOnly, writes };
}

function draftBody(at: number): Record<string, unknown> {
  return {
    kind: "reply",
    thread_id: "PRRT_1",
    text: `draft ${at}`,
    verdict: null,
    head: null,
    line_comments: [],
  };
}

async function measure(
  server: MarkhorServer,
  gh: FakeGh,
  project: string,
  sizes: PrReviewSizes,
): Promise<PrReviewResult> {
  const get: Get = (method, tail, body) =>
    call(server, method, `/v1/projects/${project}/prs${tail}`, body);

  await get("GET", `/${PR}`);

  const post = await postToShown(gh, get, sizes.reads);

  await get("GET", `/${PR}/drafts`);

  const draftPutMs = await repeat(DRAFT_PUTS, (at) =>
    timed(() => get("PUT", `/${PR}/drafts`, draftBody(at))),
  );
  const idleFrom = await callCount(gh);

  await sleep(sizes.idleSeconds * 1_000);

  return {
    postToShownMs: post.samples,
    writeCalls: post.writes,
    writeOnlyMs: post.writeOnly,
    draftPutMs,
    idleCalls: (await callCount(gh)) - idleFrom,
    idleSeconds: sizes.idleSeconds,
  };
}

/* S30: writes and drafts through a fake gh that is 300 ms slow */
export function runPrReview(
  artifacts: Artifacts,
  scripts: { gh: string; write: string },
  sizes: PrReviewSizes,
): Promise<PrReviewResult> {
  return withFakeGhServer(artifacts, scripts, ({ server, gh, project }) =>
    measure(server, gh, project, sizes),
  );
}
