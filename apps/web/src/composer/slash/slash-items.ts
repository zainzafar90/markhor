import type { AgentCommand } from "../../contract/agent/agent-commands-contract.ts";
import { fieldMatch } from "../../palette/palette-rank.ts";

export type MarkhorCommandId = "model" | "stash";

/* markhor rows run at once; agent rows insert text */
export type SlashItem =
  | { kind: "markhor"; id: MarkhorCommandId; name: string; description: string }
  | { kind: "agent"; command: AgentCommand; name: string };

const MARKHOR_COMMANDS: readonly { id: MarkhorCommandId; description: string }[] = [
  { id: "model", description: "Switch this chat's model" },
  { id: "stash", description: "Show stashed drafts" },
];

export const SLASH_LIMIT = 20;
const NAME_WEIGHT = 10;

/* the agent keeps a clashing name; ours gets a prefix */
function markhorItems(agent: readonly AgentCommand[]): SlashItem[] {
  const taken = new Set(agent.map((command) => command.name));

  return MARKHOR_COMMANDS.map((command) => ({
    kind: "markhor",
    id: command.id,
    name: taken.has(command.id) ? `markhor:${command.id}` : command.id,
    description: command.description,
  }));
}

/* name first, description second, 0 excludes */
export function slashScore(name: string, detail: string | null, query: string): number {
  const token = query.toLowerCase();

  if (token === "") {
    return 1;
  }

  const byName = fieldMatch(name.toLowerCase(), token);

  if (byName > 0) {
    return byName * NAME_WEIGHT;
  }

  return detail === null ? 0 : fieldMatch(detail.toLowerCase(), token);
}

function detailOf(item: SlashItem): string | null {
  return item.kind === "markhor" ? item.description : item.command.description;
}

/* commands only at the start; skills anywhere */
export function slashItems(
  agent: readonly AgentCommand[],
  query: string,
  atStart: boolean,
): SlashItem[] {
  const shown = agent.filter((command) => atStart || command.kind === "skill");
  const all: SlashItem[] = [
    ...(atStart ? markhorItems(agent) : []),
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
