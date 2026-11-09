import { fail, readExact, readUuid } from "../contract-reader.ts";
import { readHarness, type Harness } from "./harness-contract.ts";

const AGENT_COMMAND_KINDS = ["command", "skill"] as const;

/* skills may appear mid-message; commands only first */
type AgentCommandKind = (typeof AGENT_COMMAND_KINDS)[number];

/* name without the leading slash */
export type AgentCommand = { name: string; description: string | null; kind: AgentCommandKind };

/* conversation_id names the chat; clients refetch */
export type CommandsChangedEventBody = {
  type: "run.commands_changed";
  data: Record<string, never>;
};

/* commands null: unknown, never an empty guess */
export type AgentCommandsReply = {
  environment_id: string;
  harness: Harness;
  commands: AgentCommand[] | null;
  fetched_at: string | null;
  problem: string | null;
};

function readCommand(value: unknown, path: string): AgentCommand {
  const command = readExact(value, path, ["name", "description", "kind"]);

  return {
    name: command.str("name"),
    description: command.nullableStr("description"),
    kind: command.oneOf("kind", AGENT_COMMAND_KINDS),
  };
}

export function readAgentCommandsReply(value: unknown): AgentCommandsReply {
  const reply = readExact(value, "agent_commands", [
    "environment_id",
    "harness",
    "commands",
    "fetched_at",
    "problem",
  ]);
  const commands = reply.raw("commands");

  if (commands !== null && !Array.isArray(commands)) {
    fail("agent_commands.commands", "expected array or null");
  }

  return {
    environment_id: readUuid(reply, "environment_id"),
    harness: readHarness(reply.raw("harness"), "agent_commands.harness"),
    commands:
      commands === null
        ? null
        : commands.map((item, index) => readCommand(item, `agent_commands.commands[${index}]`)),
    fetched_at: reply.nullableStr("fetched_at"),
    problem: reply.nullableStr("problem"),
  };
}
