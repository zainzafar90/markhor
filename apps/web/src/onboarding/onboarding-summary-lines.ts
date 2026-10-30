import type { ThemeChoice } from "../theme/theme-choice.ts";
import type { Machine } from "./onboarding-agents-model.ts";
import type { SummaryLine } from "./onboarding-done.tsx";
import type { MachineInfo } from "./onboarding-machines-model.ts";
import type { OnboardingProjectItem } from "./onboarding-project.tsx";
import {
  agentsSummary,
  lookSummary,
  machinesSummary,
  projectSummary,
  type ThemeFacts,
} from "./onboarding-summary.ts";

export function onboardingSummary(input: {
  choice: ThemeChoice;
  themes: readonly ThemeFacts[];
  infos: readonly MachineInfo[];
  machines: readonly Machine[];
  projects: readonly OnboardingProjectItem[];
  projectsKnown: boolean;
}): SummaryLine[] {
  return [
    { label: "Look", value: lookSummary(input.choice, input.themes) },
    { label: input.infos.length > 1 ? "Machines" : "Machine", value: machinesSummary(input.infos) },
    { label: "Agents", value: agentsSummary(input.machines) },
    {
      label: "Project",
      value: projectSummary(
        input.projects.map((project) => project.name),
        input.projectsKnown,
      ),
    },
  ];
}
