import type { ThemeChoice } from "../theme/theme-choice.ts";
import type { ThemeScheme } from "../theme/theme-roles.ts";
import { foundNames, type Machine } from "./onboarding-agents-model.ts";
import { planOf, type MachineInfo } from "./onboarding-machines-model.ts";

export type ThemeFacts = { name: string; label: string; scheme: ThemeScheme };

const MODE_LABEL = { system: "System", light: "Light", dark: "Dark" } as const;

export function lookSummary(choice: ThemeChoice, themes: readonly ThemeFacts[]): string {
  if (choice.kind !== "named") {
    return MODE_LABEL[choice.kind];
  }

  const theme = themes.find((each) => each.name === choice.name);

  return theme ? theme.label : choice.name;
}

function machineNote(info: MachineInfo): string {
  const plan = planOf(info);

  if (plan === "asleep") {
    return `${info.label} (asleep)`;
  }

  return plan === "unreachable" ? `${info.label} (can't reach)` : info.label;
}

export function machinesSummary(infos: readonly MachineInfo[]): string {
  return infos.map(machineNote).join(", ");
}

/* a count, never a list; ACP agents count too */
export function agentsSummary(machines: readonly Machine[]): string {
  const count = new Set(machines.flatMap(foundNames)).size;

  if (count === 0) {
    return machines.some((machine) => machine.scan.kind === "checking")
      ? "Still checking"
      : "None yet";
  }

  return `${count} ${count === 1 ? "agent" : "agents"}`;
}

export function projectSummary(names: readonly string[], known: boolean): string {
  return names[0] ?? (known ? "None yet" : "Not checked yet");
}
