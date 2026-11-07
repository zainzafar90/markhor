import { readExact, type Reader } from "../contract-reader.ts";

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
};

export const DEFAULT_TOOL_FACTS: ToolFacts = {
  kind: "other",
  target: null,
  added: null,
  removed: null,
};

/* absent reads as the default */
export function readToolFacts(owner: Reader): ToolFacts | undefined {
  const raw = owner.raw("facts");

  if (raw === undefined) {
    return undefined;
  }

  const facts = readExact(raw, `${owner.path}.facts`, ["kind", "target", "added", "removed"]);

  return {
    kind: facts.oneOf("kind", TOOL_KINDS),
    target: facts.nullableStr("target"),
    added: facts.nullableUint("added"),
    removed: facts.nullableUint("removed"),
  };
}

export function toolFactsOf(tool: { facts?: ToolFacts }): ToolFacts {
  return tool.facts ?? DEFAULT_TOOL_FACTS;
}
