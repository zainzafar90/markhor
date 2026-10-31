import type {
  AgentCommand,
  AgentCommandsReply,
} from "../../contract/agent/agent-commands-contract.ts";

export type AgentCommandList = { commands: readonly AgentCommand[]; note: string | null };

const NONE: readonly AgentCommand[] = [];

export function agentCommandList(
  reply: AgentCommandsReply | undefined,
  error: Error | null,
): AgentCommandList {
  if (reply === undefined) {
    return {
      commands: NONE,
      note: error ? `Agent commands unavailable: ${error.message}` : "Loading agent commands…",
    };
  }

  if (reply.commands === null) {
    return { commands: NONE, note: `Agent commands unavailable: ${reply.problem ?? "unknown"}` };
  }

  if (error !== null) {
    return {
      commands: reply.commands,
      note: `Agent commands may be out of date: ${error.message}`,
    };
  }

  return {
    commands: reply.commands,
    note: reply.problem === null ? null : "Agent commands may be out of date",
  };
}
