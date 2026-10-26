import { call, sendText } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import type { HandoffSizes } from "./bench-sizes-handoff.ts";
import { seedHistory, withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { percentile, sleep, timed } from "./bench-stats.ts";
import { field, lastOrdinal } from "./scenario-rewind-read.ts";

const TURN_TIMEOUT_MS = 60_000;
const POLL_MS = 5;

export type HandoffResult = {
  turns: number;
  buildMs: number[];
  chipMs: number[];
  /* first send after a pick, less a plain send: the extra time before the prompt */
  extraMs: number;
  briefBytes: number;
  briefTokens: number;
  budgetTokens: number;
  /* the agent was sent exactly the text the chip showed, before the message */
  promptMatchesChip: boolean;
};

type Chip = { text: string; tokens: number; budget: number };

async function pickFresh(server: ZenroServer, chat: string): Promise<void> {
  const last = await lastOrdinal(server, chat);

  await call(server, "POST", `/v1/conversations/${chat}/agent`, {
    harness: "fake",
    fresh: true,
    last_ordinal: last,
  });
}

async function readChip(server: ZenroServer, chat: string): Promise<Chip> {
  const preview = await call(server, "GET", `/v1/conversations/${chat}/handoff`);
  const brief = field(preview, "brief");
  const text = field(brief, "text");
  const tokens = field(brief, "tokens");
  const budget = field(brief, "budget_tokens");

  if (typeof text !== "string" || typeof tokens !== "number" || typeof budget !== "number") {
    throw new Error(`the handoff preview has no brief: ${JSON.stringify(preview).slice(0, 200)}`);
  }

  return { text, tokens, budget };
}

type Shown = { kind: unknown; ordinal: number };

async function newestBlocks(server: ZenroServer, chat: string): Promise<Shown[]> {
  const page = await call(server, "GET", `/v1/conversations/${chat}/blocks`);
  const blocks = field(page, "blocks");

  return (Array.isArray(blocks) ? blocks : []).map((block) => ({
    kind: field(block, "kind"),
    ordinal: Number(field(block, "ordinal")),
  }));
}

/* the turn is done once its run status block lands; polled tightly */
async function sendAndWait(server: ZenroServer, chat: string, text: string): Promise<number> {
  const before = Math.max(...(await newestBlocks(server, chat)).map((block) => block.ordinal));
  const started = performance.now();

  await sendText(server, chat, text);

  for (;;) {
    const ended = (await newestBlocks(server, chat)).some(
      (block) => block.kind === "run_status" && block.ordinal > before,
    );

    if (ended) {
      return performance.now() - started;
    }

    if (performance.now() - started > TURN_TIMEOUT_MS) {
      throw new Error("the turn did not finish");
    }

    await sleep(POLL_MS);
  }
}

async function lastReply(server: ZenroServer, chat: string): Promise<string> {
  const page = await call(server, "GET", `/v1/conversations/${chat}/blocks`);
  const blocks = field(page, "blocks");
  const replies = (Array.isArray(blocks) ? blocks : [])
    .filter((block) => field(block, "kind") === "assistant_text")
    .toSorted((a, b) => Number(field(a, "ordinal")) - Number(field(b, "ordinal")));
  const text = field(replies.at(-1), "text");

  if (typeof text !== "string") {
    throw new Error("the chat has no reply to read the prompt from");
  }

  return text;
}

async function pickSamples(server: ZenroServer, chat: string, sizes: HandoffSizes) {
  const buildMs: number[] = [];
  const chipMs: number[] = [];
  const chips: Chip[] = [];

  for (let sample = 0; sample < sizes.pickSamples; sample += 1) {
    const start = performance.now();

    await pickFresh(server, chat);

    buildMs.push(await timed(async () => chips.push(await readChip(server, chat))));
    chipMs.push(performance.now() - start);
  }

  const chip = chips.at(-1);

  if (chip === undefined) {
    throw new Error("no pick was measured");
  }

  return { buildMs, chipMs, chip };
}

async function sendRounds(server: ZenroServer, chat: string, sizes: HandoffSizes) {
  const first: number[] = [];
  const plain: number[] = [];
  let matches = true;

  for (let round = 0; round < sizes.sendRounds; round += 1) {
    await pickFresh(server, chat);

    const chip = await readChip(server, chat);

    first.push(await sendAndWait(server, chat, `first after pick ${round}`));

    /* the fake agent echoes what it was sent */
    matches = matches && (await lastReply(server, chat)).startsWith(`Echo: ${chip.text}`);
    plain.push(await sendAndWait(server, chat, `plain send ${round}`));
  }

  return { extraMs: percentile(first, 0.5) - percentile(plain, 0.5), matches };
}

export async function runHandoff(
  artifacts: Artifacts,
  sizes: HandoffSizes,
): Promise<HandoffResult> {
  return withDataDir(async (data) => {
    const [chat = ""] = await seedHistory(artifacts, data, sizes.turns * 2, 1, ["--rewindable"]);

    return withServer(
      artifacts,
      async (server) => {
        const picked = await pickSamples(server, chat, sizes);
        const sent = await sendRounds(server, chat, sizes);

        return {
          turns: sizes.turns,
          buildMs: picked.buildMs,
          chipMs: picked.chipMs,
          extraMs: sent.extraMs,
          briefBytes: Buffer.byteLength(picked.chip.text),
          briefTokens: picked.chip.tokens,
          budgetTokens: picked.chip.budget,
          promptMatchesChip: sent.matches,
        };
      },
      data,
    );
  });
}
