import type { Block } from "../../contract/run/block-contract.ts";
import {
  toolFactsOf,
  type ToolFacts,
  type ToolKind,
} from "../../contract/run/tool-facts-contract.ts";
import { clampLabel, shortPath } from "../activity/activity-text.ts";
import { activityOf, type Activity } from "./tool-summary.ts";
import { commandLabel } from "../command-label/command-label.ts";
import { toolRowTitle } from "./tool-row-title.ts";

type Tool = Extract<Block, { kind: "tool" }>;

export type Tense = "live" | "done";

/* mono marks a target shown as code */
type RowLabel = {
  verb: string;
  target: string | null;
  counts: string | null;
  mono: boolean;
};

const KIND_OF_ACTIVITY: Record<Activity, ToolKind> = {
  command: "command",
  edit: "edit",
  read: "read",
  search: "search",
  fetch: "web",
  todo: "todo",
  other: "other",
};

function hostOf(url: string): string {
  try {
    return new URL(url).host;
  } catch {
    /* not a full URL; show as given */
    return url;
  }
}

function pick(tense: Tense, done: string, live: string): string {
  return tense === "live" ? live : done;
}

function countsOf(facts: ToolFacts): string | null {
  const parts = [
    facts.added === null ? null : `+${facts.added}`,
    facts.removed === null ? null : `−${facts.removed}`,
  ];
  const shown = parts.filter((part) => part !== null);

  return shown.length === 0 ? null : shown.join(" ");
}

function withTarget(verb: string, noun: string, target: string | null, mono: boolean): RowLabel {
  const shown = target === null ? null : clampLabel(target);

  return shown === null || shown === ""
    ? { verb: `${verb} ${noun}`.trim(), target: null, counts: null, mono: false }
    : { verb, target: shown, counts: null, mono };
}

function editLabel(facts: ToolFacts, tense: Tense): RowLabel {
  const wrote = facts.removed === null && facts.added !== null;
  const verb = wrote ? pick(tense, "Wrote", "Writing") : pick(tense, "Edited", "Editing");
  const path = facts.target === null ? null : shortPath(facts.target);

  return { ...withTarget(verb, "a file", path, true), counts: countsOf(facts) };
}

function webLabel(facts: ToolFacts, name: string, tense: Tense): RowLabel {
  if (name.toLowerCase().includes("search")) {
    return withTarget(pick(tense, "Searched", "Searching"), "the web", facts.target, true);
  }

  const host = facts.target === null ? null : hostOf(facts.target);

  return withTarget(pick(tense, "Fetched", "Fetching"), "a page", host, false);
}

function agentLabel(facts: ToolFacts, tense: Tense): RowLabel {
  const verb = pick(tense, "Started agent", "Starting agent");

  if (facts.target === null) {
    return {
      verb: pick(tense, "Started an agent", "Starting an agent"),
      target: null,
      counts: null,
      mono: false,
    };
  }

  return { verb: `${verb}:`, target: clampLabel(facts.target), counts: null, mono: false };
}

/* null means fall back */
export function toolRowLabel(
  facts: ToolFacts,
  name: string,
  tense: Tense = "done",
): RowLabel | null {
  switch (facts.kind) {
    case "command": {
      if (facts.description !== undefined) {
        return { verb: clampLabel(facts.description), target: null, counts: null, mono: false };
      }

      const command = facts.target === null ? null : commandLabel(facts.target);

      return withTarget(pick(tense, "Ran", "Running"), "a command", command, true);
    }
    case "read": {
      const path = facts.target === null ? null : shortPath(facts.target);

      return withTarget(pick(tense, "Read", "Reading"), "a file", path, true);
    }
    case "edit": {
      return editLabel(facts, tense);
    }
    case "search": {
      return withTarget(pick(tense, "Searched", "Searching"), "", facts.target, true);
    }
    case "web": {
      return webLabel(facts, name, tense);
    }
    case "mcp": {
      return withTarget(pick(tense, "Called", "Calling"), "a tool", facts.target, true);
    }
    case "agent": {
      return agentLabel(facts, tense);
    }
    case "todo":
    case "plan":
    case "other": {
      return null;
    }
  }
}

/* never blank: falls back to the name */
export function rowLabelOf(tool: Tool, live: boolean): RowLabel {
  const label = toolRowLabel(toolFactsOf(tool), tool.name, live ? "live" : "done");

  return label ?? { verb: toolRowTitle(tool), target: null, counts: null, mono: false };
}

/* old rows: the name says the kind */
export function rowKind(tool: Tool): ToolKind {
  const { kind } = toolFactsOf(tool);

  return kind === "other" ? KIND_OF_ACTIVITY[activityOf(tool)] : kind;
}
