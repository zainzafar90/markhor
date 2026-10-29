import type { StepId } from "./onboarding-steps.ts";

export type RailMark = "done" | "here" | "next" | "skipped";

export type RailItem = { id: StepId; label: string; mark: RailMark };

const RAIL_LABEL: Record<StepId, string> = {
  welcome: "Welcome",
  look: "Look",
  machines: "Machines",
  agents: "Agents",
  project: "Project",
  notifications: "Notifications",
  done: "Done",
};

function markOf(
  steps: readonly StepId[],
  current: StepId,
  skipped: ReadonlySet<StepId>,
  id: StepId,
): RailMark {
  if (id === current) {
    return "here";
  }

  const passed = current === "done" || steps.indexOf(id) < steps.indexOf(current);

  if (!passed) {
    return "next";
  }

  return skipped.has(id) ? "skipped" : "done";
}

/* the numbered steps only; welcome and done sit outside the rail */
export function railItems(
  steps: readonly StepId[],
  current: StepId,
  skipped: ReadonlySet<StepId>,
): RailItem[] {
  return steps
    .filter((id) => id !== "welcome" && id !== "done")
    .map((id) => ({ id, label: RAIL_LABEL[id], mark: markOf(steps, current, skipped, id) }));
}
