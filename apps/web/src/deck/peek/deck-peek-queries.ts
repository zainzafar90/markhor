import { keepPreviousData, queryOptions } from "@tanstack/react-query";

import { apiValue } from "../../api/api-value.ts";
import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { BlockPage } from "../../contract/run/block-contract.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatKey } from "../../environments/env-query-keys.ts";
import { pendingAsk, type DeckAsk } from "../card/deck-ask.ts";
import { lastExchange, type Exchange } from "./deck-peek-model.ts";

export type PeekActivity = Pick<ChatRow, "id" | "envKey" | "lastActivityAt" | "status">;

export const MAX_PEEK_PAGES = 5;

const peekKey = chatKey("deck-peek");

type PeekSource = { api: Pick<MarkhorApi, "getBlocks">; reportUnauthorized(): void };

export type PeekData = { exchange: Exchange; ask: DeckAsk | null };

async function readPeek(row: ChatRow, session: PeekSource, signal: AbortSignal): Promise<PeekData> {
  const exchange: Exchange = { user: null, agent: null };
  let ask: DeckAsk | null = null;
  let before: number | null = null;

  for (let pages = 0; pages < MAX_PEEK_PAGES; pages += 1) {
    signal.throwIfAborted();

    const page: BlockPage = await apiValue(session, session.api.getBlocks(row.id, before, signal));

    signal.throwIfAborted();

    /* pages arrive newest first */
    const found = lastExchange(page.blocks);

    exchange.user ??= found.user;
    exchange.agent ??= found.agent;
    ask ??= pendingAsk(page.blocks);
    before = page.next_before;

    if (before === null || (exchange.agent !== null && exchange.user !== null)) {
      break;
    }
  }

  return { exchange, ask };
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
