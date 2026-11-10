import type { CommandStatus } from "../contract/run/command-contract.ts";
import { COMPACT_COMMAND } from "../contract/conversation/context-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";

/* the newest prompt and its run */
export type SteerTurn = { runId: string; status: CommandStatus; text: string } | null;

export type SteerGateInput = {
  turn: SteerTurn;
  harness: Harness | null;
  steerHarnesses: readonly Harness[];
  /* flags beat the harness list */
  acpAgent?: AcpAgent | undefined;
  /* Stop was sent for this run */
  stopping: boolean;
  offline: boolean;
  staged: number;
  text: string;
};

export type SteerGate =
  | { kind: "hidden"; reason: string | null }
  | { kind: "off"; reason: string }
  | { kind: "ready"; runId: string };

export type SteerMode = "queue" | "steer";

export type SendChoice =
  | { kind: "queue" }
  | { kind: "steer"; runId: string }
  | { kind: "blocked"; reason: string };

export const CANNOT_STEER = "This agent cannot steer mid-turn, so Send queues the message.";

export function acpAgentOf(
  id: string | undefined,
  agents: readonly AcpAgent[] | undefined,
): AcpAgent | undefined {
  return id === undefined ? undefined : agents?.find((agent) => agent.id === id);
}

export function canSteerWith(
  harness: Harness | null,
  steerHarnesses: readonly Harness[],
  acpAgent?: AcpAgent,
): boolean {
  if (harness === null) {
    return false;
  }

  return acpAgent?.capabilities?.steer ?? steerHarnesses.includes(harness);
}

/* only a live, capable run gets a button */
export function steerGate(input: SteerGateInput): SteerGate {
  const { turn } = input;

  if (turn === null || turn.status !== "running") {
    return { kind: "hidden", reason: null };
  }

  if (input.stopping) {
    return { kind: "hidden", reason: "Stopping: this turn takes no more input." };
  }

  if (!canSteerWith(input.harness, input.steerHarnesses, input.acpAgent)) {
    return { kind: "hidden", reason: CANNOT_STEER };
  }

  if (turn.text.trim() === COMPACT_COMMAND) {
    return { kind: "off", reason: "Compacting: steer once it finishes." };
  }

  if (input.offline) {
    return { kind: "off", reason: "Offline: a steer is never queued. Your text stays here." };
  }

  if (input.staged > 0) {
    return { kind: "off", reason: "Steer sends text only. Remove the attachments to steer." };
  }

  if (input.text.trim() === COMPACT_COMMAND) {
    return { kind: "off", reason: "/compact needs its own turn. Send it as a message." };
  }

  if (input.text.trim() === "") {
    return { kind: "off", reason: "Type what the agent should change." };
  }

  return { kind: "ready", runId: turn.runId };
}

/* pending approval or question makes Send steer */
export function defaultMode(setting: SteerMode, awaitingUser: boolean): SteerMode {
  return awaitingUser ? "steer" : setting;
}

/* other: the modifier key flips the default */
export function chooseSend(gate: SteerGate, mode: SteerMode, other: boolean): SendChoice {
  const wantsSteer = (mode === "steer") !== other;

  if (!wantsSteer || gate.kind === "hidden") {
    return { kind: "queue" };
  }

  if (gate.kind === "off") {
    return { kind: "blocked", reason: gate.reason };
  }

  return { kind: "steer", runId: gate.runId };
}
