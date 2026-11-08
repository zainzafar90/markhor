import { fail, readExact, readUuid } from "../contract-reader.ts";
import { readHarness, type Harness } from "./harness-contract.ts";

/* cache: the probe failed, last good list */
const MODEL_SOURCES = ["agent", "static", "cache"] as const;

type ModelSource = (typeof MODEL_SOURCES)[number];

/* efforts null: the agent does not say */
export type ModelInfo = {
  id: string;
  label: string;
  is_default: boolean;
  efforts: string[] | null;
  /* tokens; null: the agent does not say */
  context_window: number | null;
  /* null: the agent does not say */
  accepts_images: boolean | null;
};

/* models null: unknown, never an empty guess */
export type AgentModels = {
  harness: Harness;
  source: ModelSource | null;
  fetched_at: string | null;
  models: ModelInfo[] | null;
  problem: string | null;
};

export type ModelsReply = { environment_id: string; agents: AgentModels[] };

function readEfforts(value: unknown, path: string): string[] | null {
  if (value === null) {
    return null;
  }

  if (!Array.isArray(value)) {
    return fail(path, "expected array or null");
  }

  return value.map((item, index) =>
    typeof item === "string" ? item : fail(`${path}[${index}]`, "expected string"),
  );
}

function readModel(value: unknown, path: string): ModelInfo {
  const model = readExact(
    value,
    path,
    ["id", "label", "is_default", "efforts"],
    ["context_window", "accepts_images"],
  );

  return {
    id: model.str("id"),
    label: model.str("label"),
    is_default: model.bool("is_default"),
    efforts: readEfforts(model.raw("efforts"), `${path}.efforts`),
    context_window: model.nullableUint("context_window"),
    accepts_images: model.nullableBool("accepts_images"),
  };
}

function readAgentModels(value: unknown, path: string): AgentModels {
  const agent = readExact(value, path, ["harness", "source", "fetched_at", "models", "problem"]);
  const models = agent.raw("models");

  return {
    harness: readHarness(agent.raw("harness"), `${path}.harness`),
    source: agent.nullableOneOf("source", MODEL_SOURCES),
    fetched_at: agent.nullableStr("fetched_at"),
    models:
      models === null
        ? null
        : agent.list("models").map((item, index) => readModel(item, `${path}.models[${index}]`)),
    problem: agent.nullableStr("problem"),
  };
}

export function readModelsReply(value: unknown): ModelsReply {
  const reply = readExact(value, "models", ["environment_id", "agents"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    agents: reply
      .list("agents")
      .map((item, index) => readAgentModels(item, `models.agents[${index}]`)),
  };
}
