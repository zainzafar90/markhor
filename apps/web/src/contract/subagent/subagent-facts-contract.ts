import { fail, readExact, type Reader } from "../contract-reader.ts";

const STATUSES = ["running", "completed", "failed", "stopped"] as const;

export type SubagentStatus = (typeof STATUSES)[number];

export type SubagentFacts = {
  status: SubagentStatus;
  tool_uses: number;
  total_tokens: number;
  summary?: string;
  /* tool names in order, newest 50 kept */
  steps: readonly string[];
  /* what a stop names */
  task_id?: string;
  /* the live adapter can stop it alone */
  can_stop?: boolean;
};

function readSteps(facts: Reader): string[] {
  if (facts.raw("steps") === undefined) {
    return [];
  }

  return facts.list("steps").map((step, index) => {
    if (typeof step !== "string") {
      return fail(`${facts.path}.steps[${index}]`, "expected string");
    }

    return step;
  });
}

export function readSubagentFacts(value: unknown, path: string): SubagentFacts {
  const facts = readExact(
    value,
    path,
    ["status"],
    ["tool_uses", "total_tokens", "summary", "steps", "task_id", "can_stop"],
  );
  const summary = facts.raw("summary") === undefined ? null : facts.nullableStr("summary");

  return {
    status: facts.oneOf("status", STATUSES),
    tool_uses: facts.raw("tool_uses") === undefined ? 0 : facts.uint("tool_uses"),
    total_tokens: facts.raw("total_tokens") === undefined ? 0 : facts.uint("total_tokens"),
    ...(summary === null ? {} : { summary }),
    steps: readSteps(facts),
    ...(facts.raw("task_id") === undefined ? {} : { task_id: facts.str("task_id") }),
    ...(facts.raw("can_stop") === undefined ? {} : { can_stop: facts.bool("can_stop") }),
  };
}
