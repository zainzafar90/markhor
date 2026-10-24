export type Agent = "claude" | "codex";

export const ARM_IDS = [
  "single-claude",
  "single-codex",
  "handoff",
  "review",
  "native-subagents",
  "delegation",
] as const;

export type ArmId = (typeof ARM_IDS)[number];

export type ArmShape =
  | { kind: "single"; agent: Agent }
  | { kind: "handoff"; planner: Agent; implementer: Agent }
  | { kind: "review"; authorArm: "single-claude"; reviewer: Agent }
  | { kind: "disabled"; reason: string };

export const ARMS: Record<ArmId, ArmShape> = {
  "single-claude": { kind: "single", agent: "claude" },
  "single-codex": { kind: "single", agent: "codex" },
  handoff: { kind: "handoff", planner: "claude", implementer: "codex" },
  review: { kind: "review", authorArm: "single-claude", reviewer: "codex" },
  "native-subagents": {
    kind: "disabled",
    reason: "needs the per-chat sub-agent policy and child usage (phase 5 step 1)",
  },
  delegation: { kind: "disabled", reason: "needs the delegation prototype (phase 5 step 3)" },
};

export const BASELINES: readonly ArmId[] = ["single-claude", "single-codex"];

/* every enabled arm runs with sub-agents off */
export const SUBAGENTS_OFF = "off";

export function planPrompt(task: string): string {
  return [
    task,
    "",
    "Write an implementation plan for this task only. Do not edit, create or delete any files.",
    "Name the files to change and the tests to run. Your plan goes to another agent who will implement it.",
  ].join("\n");
}

export function implementPrompt(task: string, plan: string): string {
  return [
    task,
    "",
    "Another agent wrote this plan for the task. Use it as a guide:",
    "",
    plan,
  ].join("\n");
}

export function reviewPrompt(task: string): string {
  return [
    "Review a change. The task it was written for:",
    "",
    task,
    "",
    "The change is the last commit (`git show HEAD`). Do not edit any files. List concrete bugs,",
    "missed requirements and missing tests, most severe first. Say 'No findings' if there are none.",
  ].join("\n");
}

export function fixPrompt(findings: string): string {
  return [
    "A fresh reviewer read your change and reported:",
    "",
    findings,
    "",
    "Fix the findings you agree with. Leave the rest.",
  ].join("\n");
}
