import type { ApiResult } from "../api/zenro-api.ts";
import type { AgentCommandsApi } from "../composer/slash/agent-commands-api.ts";
import type { AgentCommand } from "../contract/agent-commands-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

const COMPACT: AgentCommand = {
  name: "compact",
  description: "Summarise the chat to free context",
  kind: "command",
};

const command = (name: string, description: string): AgentCommand => ({
  name,
  description,
  kind: "command",
});

/* what each agent's own probe reports */
const LISTS: Record<Harness, AgentCommand[]> = {
  claude: [
    COMPACT,
    command("review", "Review a pull request"),
    command("init", "Write a CLAUDE.md for this project"),
    command("model", "Set the model for this session"),
    { name: "frontend-design", description: "Distinctive UI design guidance", kind: "skill" },
  ],
  codex: [COMPACT],
  opencode: [COMPACT],
  pi: [
    COMPACT,
    command("fix-tests", "Fix failing tests"),
    { name: "skill:pdf", description: null, kind: "skill" },
  ],
  acp: [],
  fake: [],
};

export function mockAgentCommandsApi(journal: MockJournal, read: Run): AgentCommandsApi {
  return {
    listAgentCommands: (conversationId) =>
      read(() => {
        const chat = journal.conversations.get(conversationId);

        if (!chat) {
          return rejection(journal, "not_found", "conversation not found");
        }

        return ok(200, {
          environment_id: journal.environmentId,
          harness: chat.harness,
          commands: LISTS[chat.harness],
          fetched_at: new Date().toISOString(),
          problem: null,
        });
      }),
  };
}
