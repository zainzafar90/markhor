import { keepPreviousData, queryOptions } from "@tanstack/react-query";

import { failureMessage, type MarkhorApi } from "../api/markhor-api.ts";
import type { Block } from "../contract/block-contract.ts";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { chatKey } from "../environments/env-query-keys.ts";
import { pendingAsk, type DeckAsk } from "./deck-ask.ts";
import { lastExchange, type Exchange } from "./deck-peek-model.ts";

export type PeekActivity = Pick<ChatRow, "id" | "envKey" | "lastActivityAt" | "status">;

const peekKey = chatKey("deck-peek");

type PeekSource = { api: Pick<MarkhorApi, "getBlocks">; reportUnauthorized(): void };

export type PeekData = { exchange: Exchange; ask: DeckAsk | null };

async function readPeek(row: ChatRow, session: PeekSource, signal: AbortSignal): Promise<PeekData> {
  const blocks: Block[] = [];
  let before: number | null = null;

  while (true) {
    signal.throwIfAborted();

    const result = await session.api.getBlocks(row.id, before, signal);

    signal.throwIfAborted();

    if (result.kind !== "ok") {
      throw new Error(failureMessage(result, session.reportUnauthorized));
    }

    blocks.push(...result.value.blocks);
    const exchange = lastExchange(blocks);

    before = result.value.next_before;

    if (before === null || (exchange.agent !== null && exchange.user !== null)) {
      return { exchange, ask: pendingAsk(blocks) };
    }
  }
}

export function peekQuery(
  row: ChatRow,
  session: PeekSource,
): ReturnType<typeof queryOptions<PeekData>> {
  const queryKey = peekKey(row.envKey, row.id);

  return queryOptions({
    queryKey,
    staleTime: Number.POSITIVE_INFINITY,
    refetchOnMount: "always",
    placeholderData: (previous, query) => {
      if (query?.queryKey.some((value, index) => value !== queryKey[index])) {
        return undefined;
      }

      return keepPreviousData(previous);
    },
    queryFn: ({ signal }) => readPeek(row, session, signal),
  });
}

export function peekRefreshDelay(previous: PeekActivity, row: PeekActivity): number | null {
  if (previous.id !== row.id || previous.envKey !== row.envKey) {
    return null;
  }

  if (previous.status === "running" && row.status !== "running") {
    return 0;
  }

  return previous.lastActivityAt === row.lastActivityAt ? null : 2_000;
}
