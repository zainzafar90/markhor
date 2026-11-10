import { useSyncSnapshot } from "../../app/app-context.tsx";
import { useConversations } from "../../conversations/use-conversations.ts";
import { acpAgentOf } from "../../steer/steer-gate.ts";
import { agentCanFork } from "./fork-gate.ts";

export function useAgentCanFork(conversationId: string): boolean {
  const { environment } = useSyncSnapshot();
  const chats = useConversations().data;
  const id = chats?.find((chat) => chat.conversation_id === conversationId)?.acp_agent;

  return agentCanFork(acpAgentOf(id, environment?.acp_agents));
}
