import { readExact, readUuid, type Reader } from "./contract-reader.ts";
import { readHarness, type Harness } from "./harness-contract.ts";
import { readCounts, type TokenCounts } from "./usage-contract.ts";

/* rolling windows ending now: 1, 7, 30 days */
export const SUMMARY_RANGES = ["day", "week", "month"] as const;

export type SummaryRange = (typeof SUMMARY_RANGES)[number];

/* counts: known runs only; null when none */
export type ModelUsageSummary = {
  model: string;
  runs: number;
  unknown_runs: number;
  counts: TokenCounts | null;
};

export type AgentUsageSummary = {
  harness: Harness;
  runs: number;
  unknown_runs: number;
  counts: TokenCounts | null;
  models: ModelUsageSummary[];
};

/* sums run deltas, never session totals; no prices */
export type UsageSummaryReply = {
  environment_id: string;
  range: SummaryRange;
  since: string;
  agents: AgentUsageSummary[];
};

function nullableCounts(reader: Reader): TokenCounts | null {
  const value = reader.raw("counts");

  return value === null ? null : readCounts(value, `${reader.path}.counts`);
}

function readModelSummary(value: unknown, path: string): ModelUsageSummary {
  const model = readExact(value, path, ["model", "runs", "unknown_runs", "counts"]);

  return {
    model: model.str("model"),
    runs: model.uint("runs"),
    unknown_runs: model.uint("unknown_runs"),
    counts: nullableCounts(model),
  };
}

function readAgentSummary(value: unknown, path: string): AgentUsageSummary {
  const agent = readExact(value, path, ["harness", "runs", "unknown_runs", "counts", "models"]);

  return {
    harness: readHarness(agent.raw("harness"), `${path}.harness`),
    runs: agent.uint("runs"),
    unknown_runs: agent.uint("unknown_runs"),
    counts: nullableCounts(agent),
    models: agent
      .list("models")
      .map((item, index) => readModelSummary(item, `${path}.models[${index}]`)),
  };
}

export function readUsageSummaryReply(value: unknown): UsageSummaryReply {
  const reply = readExact(value, "summary", ["environment_id", "range", "since", "agents"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    range: reply.oneOf("range", SUMMARY_RANGES),
    since: reply.str("since"),
    agents: reply
      .list("agents")
      .map((item, index) => readAgentSummary(item, `summary.agents[${index}]`)),
  };
}
