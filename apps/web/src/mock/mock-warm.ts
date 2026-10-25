import type { ApiResult } from "../api/zenro-api.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import type { WarmChatsReply, WarmChatsSettings } from "../contract/warm-chats-contract.ts";
import type { WarmApi } from "../warm/warm-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

const CAP_LIMIT = { two: 2, five: 5, unlimited: Number.POSITIVE_INFINITY } as const;

/* newest completed run first, one per chat */
export function mockWarmIds(events: readonly ZenroEvent[], settings: WarmChatsSettings): string[] {
  if (!settings.enabled) {
    return [];
  }

  const latest = new Map<string, boolean>();

  for (const event of events.toReversed()) {
    const chat = event.conversation_id;

    if (chat === null || latest.has(chat)) {
      continue;
    }

    if (event.type === "run.ended") {
      latest.set(chat, event.data.status === "completed");
    }

    if (event.type === "conversation.archived" || event.type === "run.started") {
      latest.set(chat, false);
    }
  }

  return [...latest]
    .filter(([, warm]) => warm)
    .map(([chat]) => chat)
    .slice(0, CAP_LIMIT[settings.cap]);
}

export function mockWarmApi(journal: MockJournal, read: Run, write: Run): WarmApi {
  let settings: WarmChatsSettings = { enabled: true, cap: "two" };

  const reply = (): ApiResult<WarmChatsReply> =>
    ok(200, {
      environment_id: journal.environmentId,
      ...settings,
      idle_minutes: 30,
      warm: mockWarmIds(journal.events, settings),
    });

  return {
    getWarmChats: () => read(reply),
    setWarmChats: (next) =>
      write(() => {
        settings = { enabled: next.enabled, cap: next.cap };

        return reply();
      }),
  };
}
