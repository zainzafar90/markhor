import type { ArmId } from "./arm-spec.ts";

export type Stage = "new" | "agent" | "patched" | "graded" | "infra_failed";

export type TurnState = {
  commandId: string;
  text: string;
  sentAtMs: number;
  runId: string | null;
  interruptId: string | null;
  end: "completed" | "failed" | "interrupted" | null;
  capped: boolean;
};

export type ChatState = {
  role: string;
  conversationId: string;
  harness: string;
  projectId: string;
  afterSeq: number;
  owned: boolean;
  cwd: string | null;
  worktreeId: string | null;
  baseCommit: string | null;
  subagentsAccepted: boolean | null;
  turns: TurnState[];
};

export type Grade =
  | { kind: "accepted"; testMs: number }
  | { kind: "rejected"; reason: "patch_failed" | "tests_failed" | "test_timeout"; testMs: number };

export type RunState = {
  runId: string;
  plan: string;
  task: string;
  arm: ArmId;
  repeat: number;
  attempt: number;
  stage: Stage;
  agentOverride: string | null;
  reviewMode: string | null;
  chats: ChatState[];
  patchFiles: number | null;
  grade: Grade | null;
  infraError: string | null;
  cleaned: boolean;
  updatedAt: string;
};

const NEXT: Record<Stage, readonly Stage[]> = {
  new: ["agent", "infra_failed"],
  agent: ["patched", "infra_failed"],
  patched: ["graded", "infra_failed"],
  graded: [],
  infra_failed: [],
};

export class StageError extends Error {}

export function advance(state: RunState, stage: Stage, now: Date): RunState {
  if (!NEXT[state.stage].includes(stage)) {
    throw new StageError(`run ${state.runId}: ${state.stage} cannot go to ${stage}`);
  }

  return { ...state, stage, updatedAt: now.toISOString() };
}

export function failInfra(state: RunState, error: string, now: Date): RunState {
  const failed = advance(state, "infra_failed", now);

  return { ...failed, infraError: error };
}

export type ResumeAction =
  | { kind: "skip" }
  | { kind: "continue" }
  | { kind: "rerun"; attempt: number }
  | { kind: "give_up"; reason: string };

/* only infrastructure failures are rerun */
export function resumeAction(state: RunState | null, maxInfraReruns: number): ResumeAction {
  if (state === null) {
    return { kind: "continue" };
  }

  if (state.stage === "graded") {
    return { kind: "skip" };
  }

  if (state.stage !== "infra_failed") {
    return { kind: "continue" };
  }

  if (state.attempt >= maxInfraReruns) {
    return { kind: "give_up", reason: `infra failed ${state.attempt + 1} times` };
  }

  if (state.arm === "review" && state.chats.some((chat) => !chat.owned && chat.turns.length > 1)) {
    return { kind: "give_up", reason: "the author chat already took a fix turn" };
  }

  return { kind: "rerun", attempt: state.attempt + 1 };
}

export function newRunState(
  base: Pick<RunState, "runId" | "plan" | "task" | "arm" | "repeat" | "attempt">,
  agentOverride: string | null,
  now: Date,
): RunState {
  return {
    ...base,
    stage: "new",
    agentOverride,
    reviewMode: null,
    chats: [],
    patchFiles: null,
    grade: null,
    infraError: null,
    cleaned: false,
    updatedAt: now.toISOString(),
  };
}

export function withChat(state: RunState, chat: ChatState): RunState {
  const known = state.chats.some((existing) => existing.role === chat.role);
  const chats = known
    ? state.chats.map((existing) => (existing.role === chat.role ? chat : existing))
    : [...state.chats, chat];

  return { ...state, chats };
}

export function chatByRole(state: RunState, role: string): ChatState | null {
  return state.chats.find((chat) => chat.role === role) ?? null;
}
