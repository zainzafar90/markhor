import { call, conversationStatuses, sendText, uuidV7 } from "./bench-api.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { sampleRssKib } from "./bench-server-rss.ts";
import { repeat, sleep, waitUntil } from "./bench-stats.ts";
import { withAcpWorld } from "./scenario-acp-world.ts";

const RUNS = 25;
const WARMUP_RUNS = 3;
const LIVE_CHATS = 8;
const POLL_MS = 2;
const FIRST_DELTA_TIMEOUT_MS = 15_000;
const LIVE_TIMEOUT_MS = 30_000;
/* the edge allows 120 writes a minute */
const PACE_MS = 1100;

export type AcpResult = {
  fakeMs: number[];
  acpMs: number[];
  liveChats: number;
  rssBeforeKib: number;
  rssLiveKib: number;
};

function hasAssistantText(page: unknown): boolean {
  if (typeof page !== "object" || page === null || !("blocks" in page)) {
    return false;
  }

  const blocks: unknown = page.blocks;

  return (
    Array.isArray(blocks) &&
    blocks.some(
      (block: unknown) =>
        typeof block === "object" &&
        block !== null &&
        "kind" in block &&
        block.kind === "assistant_text",
    )
  );
}

type ChatAgent = { harness: "fake" } | { harness: "acp"; acp_agent: string };

const FAKE_AGENT: ChatAgent = { harness: "fake" };
const QUICK_AGENT: ChatAgent = { harness: "acp", acp_agent: "quick" };
const HOLD_AGENT: ChatAgent = { harness: "acp", acp_agent: "hold" };

async function chatOf(server: MarkhorServer, cwd: string, agent: ChatAgent): Promise<string> {
  const id = uuidV7();

  await call(server, "POST", "/v1/conversations", { conversation_id: id, cwd, ...agent });

  /* the stub reports no mode Markhor can verify, so only full access runs it */
  if (agent.harness === "acp") {
    await call(server, "POST", `/v1/conversations/${id}/settings`, {
      permission_mode: "full_access",
    });
  }

  return id;
}

/* from the send to the first reply text a reader could see */
async function firstDeltaMs(server: MarkhorServer, chat: string): Promise<number> {
  const started = performance.now();

  await sendText(server, chat, "say hello");

  const deadline = started + FIRST_DELTA_TIMEOUT_MS;

  while (!hasAssistantText(await call(server, "GET", `/v1/conversations/${chat}/blocks`))) {
    if (performance.now() > deadline) {
      throw new Error(`no reply text from ${chat} in ${FIRST_DELTA_TIMEOUT_MS} ms`);
    }

    await sleep(POLL_MS);
  }

  return performance.now() - started;
}

/* every sample is a fresh chat, so each is a first turn */
async function samples(server: MarkhorServer, cwd: string, acp: boolean): Promise<number[]> {
  const agent = acp ? QUICK_AGENT : FAKE_AGENT;

  await repeat(WARMUP_RUNS, async () => firstDeltaMs(server, await chatOf(server, cwd, agent)));

  return repeat(RUNS, async () => {
    await sleep(PACE_MS);

    return firstDeltaMs(server, await chatOf(server, cwd, agent));
  });
}

async function liveRss(server: MarkhorServer, cwd: string): Promise<number> {
  const chats: string[] = [];

  for (let index = 0; index < LIVE_CHATS; index += 1) {
    const chat = await chatOf(server, cwd, HOLD_AGENT);

    chats.push(chat);
    await sendText(server, chat, "hold on");
    await sleep(PACE_MS);
  }

  await waitUntil(
    async () => {
      const statuses = await conversationStatuses(server);

      return chats.every((chat) => statuses.get(chat) === "running");
    },
    LIVE_TIMEOUT_MS,
    "every held ACP chat to run",
  );
  await sleep(500);

  return sampleRssKib(server.pid);
}

export function runAcp(artifacts: Artifacts): Promise<AcpResult> {
  return withAcpWorld(artifacts, async ({ server, repo }) => {
    const fakeMs = await samples(server, repo, false);
    const acpMs = await samples(server, repo, true);
    const rssBeforeKib = await sampleRssKib(server.pid);
    const rssLiveKib = await liveRss(server, repo);

    return { fakeMs, acpMs, liveChats: LIVE_CHATS, rssBeforeKib, rssLiveKib };
  });
}
