import { readContextFill, type ContextFill } from "../conversation/context-contract.ts";
import { readExact, readUuid, type Reader } from "../contract-reader.ts";
import { readMcpServer, type McpServerState } from "./mcp-server-contract.ts";
import { readHarness, type Harness } from "./harness-contract.ts";
import { readCounts, type TokenCounts } from "./usage-contract.ts";

/* rolling windows ending now: 1, 7, 30 days */
export const SUMMARY_RANGES = ["day", "week", "month"] as const;

export type SummaryRange = (typeof SUMMARY_RANGES)[number];

/* partial_runs null: server predates it */
export type ModelUsageSummary = {
  model: string;
  runs: number;
  unknown_runs: number;
  partial_runs: number | null;
  counts: TokenCounts | null;
};

export type AgentUsageSummary = Omit<ModelUsageSummary, "model"> & {
  harness: Harness;
  models: ModelUsageSummary[];
};

/* one chat's runs, summed like the summary */
export type ChatUsageReply = {
  environment_id: string;
  conversation_id: string;
  runs: number;
  unknown_runs: number;
  partial_runs: number;
  counts: TokenCounts | null;
  /* null: unknown, or a server that predates it */
  context: ContextFill | null;
  /* empty: none reported, or an older server */
  mcp_servers: McpServerState[];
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

function optionalUint(reader: Reader, key: string): number | null {
  return reader.raw(key) === undefined ? null : reader.uint(key);
}

function readModelSummary(value: unknown, path: string): ModelUsageSummary {
  const keys = ["model", "runs", "unknown_runs", "counts"];
  const model = readExact(value, path, keys, ["partial_runs"]);

  return {
    model: model.str("model"),
    runs: model.uint("runs"),
    unknown_runs: model.uint("unknown_runs"),
    partial_runs: optionalUint(model, "partial_runs"),
    counts: nullableCounts(model),
  };
}

function readAgentSummary(value: unknown, path: string): AgentUsageSummary {
  const keys = ["harness", "runs", "unknown_runs", "counts", "models"];
  const agent = readExact(value, path, keys, ["partial_runs"]);

  return {
    harness: readHarness(agent.raw("harness"), `${path}.harness`),
    runs: agent.uint("runs"),
    unknown_runs: agent.uint("unknown_runs"),
    partial_runs: optionalUint(agent, "partial_runs"),
    counts: nullableCounts(agent),
    models: agent
      .list("models")
      .map((item, index) => readModelSummary(item, `${path}.models[${index}]`)),
  };
}

export function readChatUsageReply(value: unknown): ChatUsageReply {
  const keys = ["environment_id", "conversation_id", "runs", "unknown_runs", "partial_runs"];
  const reply = readExact(value, "chat_usage", [...keys, "counts"], ["context", "mcp_servers"]);
  const context = reply.raw("context");
  const servers = reply.raw("mcp_servers") === undefined ? [] : reply.list("mcp_servers");

  return {
    context:
      context === undefined || context === null
        ? null
        : readContextFill(context, "chat_usage.context"),
    environment_id: readUuid(reply, "environment_id"),
    conversation_id: readUuid(reply, "conversation_id"),
    runs: reply.uint("runs"),
    unknown_runs: reply.uint("unknown_runs"),
    partial_runs: reply.uint("partial_runs"),
    counts: nullableCounts(reply),
    mcp_servers: servers.map((item, index) =>
      readMcpServer(item, `chat_usage.mcp_servers[${index}]`),
    ),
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
