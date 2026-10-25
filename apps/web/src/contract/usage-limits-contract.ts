import { fail, readExact, readUuid, type Reader } from "./contract-reader.ts";
import { readHarness, type Harness } from "./harness-contract.ts";

/* used_fraction 0..1; null: not reported, never 0 */
export type LimitWindow = {
  id: string;
  label: string;
  used_fraction: number | null;
  resets_at: string | null;
};

/* data of usage.limits_observed; latest per agent */
export type UsageLimits = {
  harness: Harness;
  windows: LimitWindow[];
  plan: string | null;
  observed_at: string;
};

export const LIMITS_SOURCES = ["reported", "unsupported"] as const;

export type LimitsSource = (typeof LIMITS_SOURCES)[number];

/* source null: server predates it */
export type AgentLimits = {
  harness: Harness;
  latest: UsageLimits | null;
  source: LimitsSource | null;
};

export type LimitsReply = { environment_id: string; agents: AgentLimits[] };

function readFraction(reader: Reader, key: string): number | null {
  const fraction = reader.nullableNumber(key);

  if (fraction !== null && (fraction < 0 || fraction > 1)) {
    fail(`${reader.path}.${key}`, "expected a fraction from 0 to 1");
  }

  return fraction;
}

function readWindow(value: unknown, path: string): LimitWindow {
  const window = readExact(value, path, ["id", "label", "used_fraction", "resets_at"]);

  return {
    id: window.str("id"),
    label: window.str("label"),
    used_fraction: readFraction(window, "used_fraction"),
    resets_at: window.nullableStr("resets_at"),
  };
}

export function readUsageLimits(value: unknown, path: string): UsageLimits {
  const limits = readExact(value, path, ["harness", "windows", "plan", "observed_at"]);

  return {
    harness: readHarness(limits.raw("harness"), `${path}.harness`),
    windows: limits
      .list("windows")
      .map((item, index) => readWindow(item, `${path}.windows[${index}]`)),
    plan: limits.nullableStr("plan"),
    observed_at: limits.str("observed_at"),
  };
}

function readAgentLimits(value: unknown, path: string): AgentLimits {
  const agent = readExact(value, path, ["harness", "latest"], ["source"]);
  const latest = agent.raw("latest");

  return {
    harness: readHarness(agent.raw("harness"), `${path}.harness`),
    latest: latest === null ? null : readUsageLimits(latest, `${path}.latest`),
    source: agent.nullableOneOf("source", LIMITS_SOURCES),
  };
}

export function readLimitsReply(value: unknown): LimitsReply {
  const reply = readExact(value, "limits", ["environment_id", "agents"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    agents: reply
      .list("agents")
      .map((item, index) => readAgentLimits(item, `limits.agents[${index}]`)),
  };
}
