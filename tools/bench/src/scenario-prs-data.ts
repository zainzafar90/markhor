import { chmod, copyFile, mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

export const HEAD = "3f9c2a71b0d84e5a96c1e7d2b4a8f0c35d6e1a92";
export const BIG_FILES = 300;
export const CACHED_PRS = 20;
const LIST_ROWS = 50;

function view(number: number, files: number): string {
  return JSON.stringify({
    number,
    url: `https://github.com/zain/site/pull/${number}`,
    title: `PR ${number}`,
    body: "Adds a share sheet.\n".repeat(20),
    author: { login: "zain", is_bot: false },
    state: "OPEN",
    isDraft: false,
    headRefName: "feature",
    baseRefName: "main",
    headRefOid: HEAD,
    reviewDecision: "CHANGES_REQUESTED",
    mergeable: "MERGEABLE",
    additions: files * 2,
    deletions: files,
    changedFiles: files,
    updatedAt: "2026-10-26T08:45:00Z",
  });
}

function checks(count: number): string {
  const nodes = Array.from({ length: count }, (_, at) => ({
    __typename: "CheckRun",
    name: `check-${at}`,
    status: "COMPLETED",
    conclusion: "SUCCESS",
    detailsUrl: `https://github.com/zain/site/actions/runs/${9000 + at}`,
    startedAt: "2026-10-26T09:00:00Z",
    completedAt: "2026-10-26T09:01:31Z",
    isRequired: false,
  }));

  return graphql({
    headRefOid: HEAD,
    viewerDidAuthor: true,
    viewerLatestReviewRequest: null,
    commits: {
      nodes: [{ commit: { statusCheckRollup: { contexts: { totalCount: count, nodes } } } }],
    },
  });
}

function comment(id: number): object {
  return {
    databaseId: id,
    author: { login: "reviewer", __typename: "User" },
    body: "Why not close on blur?\n".repeat(4),
    createdAt: "2026-10-26T08:30:00Z",
    url: `https://github.com/zain/site/pull/1#discussion_r${id}`,
  };
}

function threads(count: number): string {
  const nodes = Array.from({ length: count }, (_, at) => ({
    id: `PRRT_${at}`,
    isResolved: false,
    isOutdated: false,
    viewerCanResolve: true,
    path: `src/f${at}.ts`,
    line: 2,
    startLine: null,
    diffSide: "RIGHT",
    comments: { totalCount: 1, nodes: [comment(at)] },
  }));

  return graphql({
    comments: { totalCount: count, nodes: nodes.map((_, at) => comment(10_000 + at)) },
    reviews: { totalCount: 0, nodes: [] },
    reviewThreads: { totalCount: count, nodes },
  });
}

function graphql(pull: object): string {
  return JSON.stringify({ data: { repository: { pullRequest: pull } } });
}

function diff(files: number): string {
  return Array.from(
    { length: files },
    (_, at) =>
      `diff --git a/src/f${at}.ts b/src/f${at}.ts\n--- a/src/f${at}.ts\n+++ b/src/f${at}.ts\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n`,
  ).join("");
}

function list(): string {
  return JSON.stringify(
    Array.from({ length: LIST_ROWS }, (_, at) => ({
      number: at + 1,
      url: `https://github.com/zain/site/pull/${at + 1}`,
      title: `PR ${at + 1}`,
      author: { login: at % 2 === 0 ? "zain" : "other" },
      headRefName: "feature",
      baseRefName: "main",
      isDraft: false,
      statusCheckRollup: [{ status: "COMPLETED", conclusion: "SUCCESS" }],
      reviewDecision: "",
      reviewRequests: [],
      mergeable: "MERGEABLE",
      additions: 3,
      deletions: 1,
      updatedAt: "2026-10-26T08:45:00Z",
    })),
  );
}

export type FakeGh = { bin: string; state: string };

/* the shared fake gh, a state folder, and PRs 1..20 plus a 300-file PR 300 */
export async function installFakeGh(
  root: string,
  script: string,
  writeScript: string | null = null,
): Promise<FakeGh> {
  const bin = join(root, "fakebin");
  const state = join(root, "fakegh");

  await mkdir(bin, { recursive: true });
  await mkdir(state, { recursive: true });
  await copyFile(script, join(bin, "gh"));
  await chmod(join(bin, "gh"), 0o755);

  if (writeScript !== null) {
    await copyFile(writeScript, join(bin, "gh-write"));
    await chmod(join(bin, "gh-write"), 0o755);
  }

  await writeFile(join(state, "pr-list.json"), list());
  await writeFile(join(state, "graphql-checks.json"), checks(100));
  await writeFile(join(state, "graphql-threads.json"), threads(100));

  for (const number of [...Array.from({ length: CACHED_PRS }, (_, at) => at + 1), BIG_FILES]) {
    const files = number === BIG_FILES ? BIG_FILES : 3;

    await writeFile(join(state, `view-${number}.json`), view(number, files));
    await writeFile(join(state, `diff-${number}.patch`), diff(files));
  }

  return { bin, state };
}
