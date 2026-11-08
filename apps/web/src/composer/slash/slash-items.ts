import type { AgentCommand } from "../../contract/agent/agent-commands-contract.ts";
import { fieldMatch } from "../../palette/palette-rank.ts";

export type MarkhorCommandId = "model" | "stash" | "plan";

export type SlashItem =
  | { kind: "markhor"; id: MarkhorCommandId; name: string; description: string }
  | { kind: "agent"; command: AgentCommand; name: string };

const MARKHOR_COMMANDS: readonly { id: MarkhorCommandId; description: string }[] = [
  { id: "model", description: "Switch this chat's model" },
  { id: "stash", description: "Show stashed drafts" },
  { id: "plan", description: "Turn plan mode on or off" },
];

const SLASH_LIMIT = 20;
const NAME_WEIGHT = 10;
const FUZZY_SCORE = 0.5;

/* agent keeps clashing names; ours gets prefix */
function markhorItems(agent: readonly AgentCommand[], planSupported: boolean): SlashItem[] {
  const taken = new Set(agent.map((command) => command.name));
  const offered = MARKHOR_COMMANDS.filter((command) => planSupported || command.id !== "plan");

  return offered.map((command) => ({
    kind: "markhor",
    id: command.id,
    name: taken.has(command.id) ? `markhor:${command.id}` : command.id,
    description: command.description,
  }));
}

/* name first, description second, 0 excludes */
function slashScore(name: string, detail: string | null, query: string): number {
  const token = query.toLowerCase();

  if (token === "") {
    return 1;
  }

  const byName = fieldMatch(name.toLowerCase(), token);

  if (byName > 0) {
    return byName * NAME_WEIGHT;
  }

  const byDetail = detail === null ? 0 : fieldMatch(detail.toLowerCase(), token);

  if (byDetail > 0) {
    return byDetail;
  }

  return isSubsequence(name.toLowerCase(), token) ? FUZZY_SCORE : 0;
}

function isSubsequence(field: string, token: string): boolean {
  let next = 0;

  for (const char of field) {
    if (char === token[next]) {
      next += 1;
    }
  }

  return next === token.length;
}

function detailOf(item: SlashItem): string | null {
  return item.kind === "markhor" ? item.description : item.command.description;
}

/* commands only at the start; skills anywhere */
export function slashItems(
  agent: readonly AgentCommand[],
  query: string,
  atStart: boolean,
  planSupported = false,
): SlashItem[] {
  const shown = agent.filter((command) => atStart || command.kind === "skill");
  const all: SlashItem[] = [
    ...(atStart ? markhorItems(agent, planSupported) : []),
    ...shown.map((command): SlashItem => ({ kind: "agent", command, name: command.name })),
  ];

  return all
    .map((item) => ({ item, score: slashScore(item.name, detailOf(item), query) }))
    .filter((each) => each.score > 0)
    .toSorted((one, two) => two.score - one.score)
    .slice(0, SLASH_LIMIT)
    .map((each) => each.item);
}

/* what replaces the typed token on pick */
export function slashInsert(item: Extract<SlashItem, { kind: "agent" }>): string {
  return `/${item.name} `;
}
