import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { ThemeChoice } from "../theme/theme-choice.ts";
import type { ThemeScheme } from "../theme/theme-roles.ts";
import { readyAgents, type Machine } from "./onboarding-agents-model.ts";
import { planOf, type MachineInfo } from "./onboarding-machines-model.ts";

export type ThemeFacts = { name: string; label: string; scheme: ThemeScheme };

const MODE_LABEL = { system: "System", light: "Light", dark: "Dark" } as const;

const SCHEME_LABEL: Record<ThemeScheme, string> = { light: "Light", dark: "Dark" };

export function lookSummary(choice: ThemeChoice, themes: readonly ThemeFacts[]): string {
  if (choice.kind !== "named") {
    return MODE_LABEL[choice.kind];
  }

  const theme = themes.find((each) => each.name === choice.name);

  return theme ? `${SCHEME_LABEL[theme.scheme]} · ${theme.label}` : choice.name;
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

export function agentsSummary(machines: readonly Machine[]): string {
  const parts = machines.flatMap((machine) => {
    const names = readyAgents(machine).map((view) => HARNESS_LABEL[view.harness]);

    if (machine.scan.kind === "checking") {
      return [`Still checking ${machine.label}`];
    }

    return names.length === 0 ? [] : [`${names.join(", ")} on ${machine.label}`];
  });

  return parts.length === 0 ? "None ready yet" : parts.join("; ");
}

export function projectSummary(names: readonly string[], known: boolean): string {
  return names[0] ?? (known ? "None yet" : "Not checked yet");
}
