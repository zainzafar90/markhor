import type { ContinueChat } from "./continue-chat-context.ts";
import type { ConversationCreator } from "../../conversations/use-conversation-creator.ts";
import { deliverPrompt } from "../../shell/prompt-link/prompt-link-held.ts";
import type { ChatWorkspace } from "../../shell/chat-workspace.ts";

export function continueChatFor(
  workspace: ChatWorkspace | null,
  creator: ConversationCreator,
  open: (id: string) => void,
): ContinueChat | null {
  const summary = workspace?.summary;

  if (!workspace || !summary) {
    return null;
  }

  return (text) => {
    const id = creator.create({
      envKey: workspace.envKey,
      projectId: summary.project_id,
      harness: summary.harness,
      ...(summary.acp_agent === undefined ? {} : { acpAgent: summary.acp_agent }),
      mode: null,
    });

    open(id);
    deliverPrompt(text, id);
  };
}
