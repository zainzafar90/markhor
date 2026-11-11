import {
  fail,
  readExact,
  readOptionalFlag,
  readOptionalStr,
  type Reader,
} from "../contract-reader.ts";
import { readSubagentFacts, type SubagentFacts } from "../subagent/subagent-facts-contract.ts";

const TOOL_KINDS = [
  "read",
  "edit",
  "command",
  "search",
  "web",
  "mcp",
  "agent",
  "todo",
  "plan",
  "other",
] as const;

export type ToolKind = (typeof TOOL_KINDS)[number];

export type ToolFacts = {
  kind: ToolKind;
  target: string | null;
  added: number | null;
  removed: number | null;
  /* every changed file when several; absent otherwise */
  paths?: readonly string[];
  /* absent unless the agent reported one */
  exit_code?: number;
  /* only an Agent call that ran a sub-agent */
  subagent?: SubagentFacts;
  /* a command's own plain-words summary; untrusted */
  description?: string;
  /* a command started in the background */
  background?: true;
  /* the background task id a stop call names */
  stops?: string;
};

export const DEFAULT_TOOL_FACTS: ToolFacts = {
  kind: "other",
  target: null,
  added: null,
  removed: null,
};

function readPaths(facts: Reader): string[] {
  return facts.list("paths").map((path, index) => {
    if (typeof path !== "string") {
      return fail(`${facts.path}.paths[${index}]`, "expected string");
    }

    return path;
  });
}

/* a signal exit can be negative */
export function readExitCode(owner: Reader): number | undefined {
  if (owner.raw("exit_code") === undefined) {
    return undefined;
  }

  const code = owner.nullableNumber("exit_code");

  if (code === null) {
    return undefined;
  }

  return Number.isInteger(code) ? code : fail(`${owner.path}.exit_code`, "expected integer");
}

/* absent reads as the default */
export function readToolFacts(owner: Reader): ToolFacts | undefined {
  const raw = owner.raw("facts");

  if (raw === undefined) {
    return undefined;
  }

  const facts = readExact(
    raw,
    `${owner.path}.facts`,
    ["kind", "target", "added", "removed"],
    ["paths", "exit_code", "subagent", "description", "background", "stops"],
  );
  const paths = facts.raw("paths") === undefined ? undefined : readPaths(facts);
  const exit = readExitCode(facts);
  const subagent = facts.raw("subagent");
  const description = readOptionalStr(facts, "description");
  const stops = readOptionalStr(facts, "stops");
  const background = readOptionalFlag(facts, "background");

  return {
    kind: facts.oneOf("kind", TOOL_KINDS),
    target: facts.nullableStr("target"),
    added: facts.nullableUint("added"),
    removed: facts.nullableUint("removed"),
    ...(paths === undefined ? {} : { paths }),
    ...(exit === undefined ? {} : { exit_code: exit }),
    ...(subagent === undefined
      ? {}
      : { subagent: readSubagentFacts(subagent, `${facts.path}.subagent`) }),
    ...(description === null || description === "" ? {} : { description }),
    ...(background ? { background: true as const } : {}),
    ...(stops === null ? {} : { stops }),
  };
}

export function toolFactsOf(tool: { facts?: ToolFacts }): ToolFacts {
  return tool.facts ?? DEFAULT_TOOL_FACTS;
}

/* target alone for one file */
export function editPathsOf(facts: ToolFacts): readonly string[] {
  if (facts.paths !== undefined && facts.paths.length > 0) {
    return facts.paths;
  }

  return facts.target === null ? [] : [facts.target];
}
