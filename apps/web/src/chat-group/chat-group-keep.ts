import type { KeepGroupReply } from "../contract/conversation/chat-group-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import type { ChatGroupApi } from "./chat-group-api.ts";

type KeepOutcome =
  | { kind: "kept"; reply: KeepGroupReply }
  | { kind: "failed"; message: string }
  | { kind: "unauthorized" };

export function keepConfirmText(label: string, others: number): string {
  const chats = others === 1 ? "1 other chat is" : `${others} other chats are`;

  return `Keep ${label}? ${chats} archived and any running turn stopped. Their worktrees stay until you clean them up.`;
}

export async function keepChat(
  api: Pick<ChatGroupApi, "keepGroupChat">,
  groupId: string,
  conversationId: string,
  envLabel: string,
): Promise<KeepOutcome> {
  const result = await api.keepGroupChat(groupId, { conversation_id: conversationId });

  if (result.kind === "ok") {
    return { kind: "kept", reply: result.value };
  }

  if (result.kind === "rejected" && result.status === 401) {
    return { kind: "unauthorized" };
  }

  return { kind: "failed", message: workspaceErrorCopy(result, { envLabel }) };
}
