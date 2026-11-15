import type { ContextFill } from "../contract/conversation/context-contract.ts";
import type { EventBody } from "../contract/run/event-contract.ts";
import type { LiveStep } from "./tool/mock-live-script.ts";
import type { MockJournal } from "./mock-journal.ts";

const MOCK_WINDOW = 200_000;
const FIRST_FILL = 18_000;
const FILL_PER_RUN = 23_000;
const AFTER_COMPACT = 9_400;
const COMPACT_MS = 1_200;

/* the server's fold: newest reading wins, compaction resets */
export function mockChatContext(journal: MockJournal, conversationId: string): ContextFill | null {
  const readings = journal.events.filter(
    (event) =>
      event.conversation_id === conversationId &&
      (event.type === "run.context" || event.type === "run.compacted"),
  );
  const latest = readings.at(-1);

  if (latest?.type === "run.context") {
    return latest.data;
  }

  if (latest?.type === "run.compacted" && latest.data.after_tokens !== null) {
    return { used_tokens: latest.data.after_tokens, window_tokens: MOCK_WINDOW };
  }

  return null;
}

export function mockStartedRuns(journal: MockJournal, conversationId: string): number {
  return journal.events.filter(
    (event) => event.conversation_id === conversationId && event.type === "run.started",
  ).length;
}

export function mockContextStep(journal: MockJournal, conversationId: string): EventBody {
  const current = mockChatContext(journal, conversationId);
  const used = current === null ? FIRST_FILL : current.used_tokens + FILL_PER_RUN;

  return {
    type: "run.context",
    data: { used_tokens: Math.min(used, MOCK_WINDOW), window_tokens: MOCK_WINDOW },
  };
}

export function mockCompactSteps(
  journal: MockJournal,
  conversationId: string,
  runId: string,
): Array<EventBody | LiveStep> {
  const before = mockChatContext(journal, conversationId)?.used_tokens ?? null;

  return [
    { type: "run.compacting", data: { trigger: "manual" } },
    { live: { tool_id: "compaction", text: "" }, waitMs: COMPACT_MS },
    {
      type: "run.compacted",
      data: { block_id: `cmp:${runId}:0`, before_tokens: before, after_tokens: AFTER_COMPACT },
    },
  ];
}

export function mockRunUsage(): EventBody {
  return {
    type: "run.usage",
    data: {
      scope: "self_only",
      completeness: "complete",
      run: {
        uncached_input_tokens: 200,
        cache_read_tokens: 1000,
        cache_write_tokens: null,
        cache_write_5m_tokens: null,
        cache_write_1h_tokens: null,
        output_tokens: 180,
        reported_cost_usd: null,
      },
      session: null,
      models: [],
    },
  };
}
