import { fail, readExact, type Reader } from "../contract-reader.ts";

export const TOOL_KINDS = [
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
    ["paths"],
  );
  const paths = facts.raw("paths") === undefined ? undefined : readPaths(facts);

  return {
    kind: facts.oneOf("kind", TOOL_KINDS),
    target: facts.nullableStr("target"),
    added: facts.nullableUint("added"),
    removed: facts.nullableUint("removed"),
    ...(paths === undefined ? {} : { paths }),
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
