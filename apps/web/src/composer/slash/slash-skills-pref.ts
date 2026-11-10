import { createFlagStore } from "../../markdown/rich/rich-flag-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";
import type { AgentCommand } from "../../contract/agent/agent-commands-contract.ts";

export const slashHideSkillsFlag = createFlagStore("markhor.slash-hide-skills", deviceStorage);

export function withoutSkills(
  commands: readonly AgentCommand[],
  hide: boolean,
): readonly AgentCommand[] {
  return hide ? commands.filter((command) => command.kind !== "skill") : commands;
}

/* only slash hides skills */
export function menuCommands(
  kind: string | undefined,
  commands: readonly AgentCommand[],
  hide: boolean,
): readonly AgentCommand[] {
  return kind === "skill" ? commands : withoutSkills(commands, hide);
}
