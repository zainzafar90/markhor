export const STEP_IDS = [
  "welcome",
  "look",
  "machines",
  "agents",
  "project",
  "notifications",
  "done",
] as const;

export type StepId = (typeof STEP_IDS)[number];

export type FlowKind = "desktop" | "phone";

export type Position = { number: number; total: number };

export const STEP_TITLE: Record<StepId, string> = {
  welcome: "Welcome to Zenro",
  look: "Make it yours",
  machines: "Your machines",
  agents: "Your agents",
  project: "Your first project",
  notifications: "Stay in the loop",
  done: "You're all set",
};

export function isStepId(value: unknown): value is StepId {
  return STEP_IDS.some((id) => id === value);
}

/* phone leaves out machines, agents and project */
export function flowSteps(kind: FlowKind, canNotify: boolean): readonly StepId[] {
  if (kind === "phone") {
    return ["welcome", "look", "notifications", "done"];
  }

  return STEP_IDS.filter((id) => id !== "notifications" || canNotify);
}

/* welcome and done are not counted */
export function positionOf(steps: readonly StepId[], step: StepId): Position | null {
  if (step === "welcome" || step === "done") {
    return null;
  }

  const counted = steps.filter((id) => id !== "welcome" && id !== "done");
  const index = counted.indexOf(step);

  return index === -1 ? null : { number: index + 1, total: counted.length };
}

export function stepAfter(steps: readonly StepId[], step: StepId): StepId | null {
  return steps[steps.indexOf(step) + 1] ?? null;
}

export function stepBefore(steps: readonly StepId[], step: StepId): StepId | null {
  const index = steps.indexOf(step);

  return index > 0 ? (steps[index - 1] ?? null) : null;
}

/* a saved step this flow lacks moves forward, never back */
export function resolveStep(steps: readonly StepId[], saved: StepId): StepId {
  const later = STEP_IDS.slice(STEP_IDS.indexOf(saved)).find((id) => steps.includes(id));

  return later ?? "done";
}

export function stepAnnouncement(steps: readonly StepId[], step: StepId): string {
  const position = positionOf(steps, step);
  const title = STEP_TITLE[step];

  return position === null ? title : `Step ${position.number} of ${position.total}, ${title}`;
}
