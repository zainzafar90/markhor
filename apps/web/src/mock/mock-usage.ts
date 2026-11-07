import type { Harness } from "../contract/agent/harness-contract.ts";
import type { TokenCounts } from "../contract/agent/usage-contract.ts";
import type { AgentLimits, LimitsReply } from "../contract/agent/usage-limits-contract.ts";
import type {
  AgentUsageSummary,
  ChatUsageReply,
  SummaryRange,
  UsageSummaryReply,
} from "../contract/agent/usage-summary-contract.ts";
import type { UsageApi } from "../usage/usage-api.ts";
import { mockAccountLimits } from "./mock-accounts.ts";
import { mockChatContext, mockStartedRuns } from "./mock-context.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, type Run } from "./mock-reply.ts";

const HOUR = 3_600_000;
const RANGE_DAYS: Record<SummaryRange, number> = { day: 1, week: 7, month: 30 };

const at = (offsetMs: number): string => new Date(Date.now() + offsetMs).toISOString();

function mockLimits(harness: Harness): AgentLimits {
  if (harness === "claude") {
    const windows = [
      { id: "five_hour", label: "5-hour", used_fraction: 0.62, resets_at: at(2.2 * HOUR) },
      { id: "seven_day", label: "Weekly", used_fraction: 0.31, resets_at: at(97 * HOUR) },
      { id: "seven_day_opus", label: "Weekly Opus", used_fraction: null, resets_at: null },
    ];

    return {
      harness,
      latest: { harness, windows, plan: "max", observed_at: at(-0.4 * HOUR) },
      source: "reported",
    };
  }

  if (harness === "codex") {
    const windows = [
      { id: "codex:primary", label: "5-hour", used_fraction: 0.94, resets_at: at(0.6 * HOUR) },
    ];

    return {
      harness,
      latest: { harness, windows, plan: "plus", observed_at: at(-0.1 * HOUR) },
      source: "reported",
    };
  }

  return { harness, latest: null, source: harness === "fake" ? "reported" : "unsupported" };
}

function counts(scale: number, costKnown: boolean): TokenCounts {
  return {
    uncached_input_tokens: Math.round(41_200 * scale),
    cache_read_tokens: Math.round(1_860_000 * scale),
    cache_write_tokens: Math.round(212_000 * scale),
    cache_write_5m_tokens: 0,
    cache_write_1h_tokens: Math.round(212_000 * scale),
    output_tokens: Math.round(38_900 * scale),
    reported_cost_usd: costKnown ? 4.8 * scale : null,
  };
}

function mockSummary(harness: Harness, days: number): AgentUsageSummary | null {
  if (harness === "claude") {
    const runs = 6 * days;

    return {
      harness,
      runs,
      unknown_runs: 0,
      partial_runs: days,
      counts: counts(days, true),
      models: [
        {
          model: "claude-opus-5-5",
          runs: runs - days,
          unknown_runs: 0,
          partial_runs: days,
          counts: counts(days * 0.8, true),
        },
        {
          model: "claude-sonnet-5",
          runs: days,
          unknown_runs: 0,
          partial_runs: 0,
          counts: counts(days * 0.2, true),
        },
      ],
    };
  }

  if (harness === "codex") {
    return {
      harness,
      runs: 2 * days,
      unknown_runs: days,
      partial_runs: 0,
      counts: counts(days / 3, false),
      models: [
        {
          model: "gpt-5.5-codex",
          runs: 2 * days,
          unknown_runs: days,
          partial_runs: 0,
          counts: counts(days / 3, false),
        },
      ],
    };
  }

  return null;
}

export function mockUsageApi(journal: MockJournal, read: Run): UsageApi {
  return {
    getUsageLimits: () =>
      read(() => {
        const reply: LimitsReply = {
          environment_id: journal.environmentId,
          agents: journal.harnesses.map(mockLimits),
          accounts: mockAccountLimits(journal),
        };

        return ok(200, reply);
      }),
    getUsageSummary: (range) =>
      read(() => {
        const days = RANGE_DAYS[range];
        const reply: UsageSummaryReply = {
          environment_id: journal.environmentId,
          range,
          since: at(-days * 24 * HOUR),
          agents: journal.harnesses.flatMap((harness) => mockSummary(harness, days) ?? []),
        };

        return ok(200, reply);
      }),
    authenticateMcp: () =>
      read(() =>
        ok(200, {
          environment_id: journal.environmentId,
          authorization_url: "https://example.com/authorize",
        }),
      ),
    getChatUsage: (conversationId) =>
      read(() => {
        const reply: ChatUsageReply = {
          environment_id: journal.environmentId,
          conversation_id: conversationId,
          runs: 3 + mockStartedRuns(journal, conversationId),
          unknown_runs: 0,
          partial_runs: 1,
          counts: counts(0.05, true),
          context: mockChatContext(journal, conversationId),
          mcp_servers: [
            { name: "github", state: "connected" },
            { name: "linear", state: "needs_auth" },
          ],
        };

        return ok(200, reply);
      }),
  };
}
