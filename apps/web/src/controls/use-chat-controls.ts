import { DEFAULT_EFFORT, type AgentControls } from "../contract/agent/agent-controls-contract.ts";
import { useChatSetting, type ChatSetting } from "../models/use-chat-setting.ts";

export type ChatControls = { effort: ChatSetting; mode: ChatSetting; plan: ChatSetting };

/* saved null: the chat list has not loaded */
export function useChatControls(conversationId: string, saved: AgentControls | null): ChatControls {
  return {
    effort: useChatSetting(conversationId, "effort", saved?.effort ?? null, DEFAULT_EFFORT),
    mode: useChatSetting(conversationId, "permission_mode", saved?.permission_mode ?? null, "ask"),
    plan: useChatSetting(conversationId, "plan", saved?.plan ?? null, "off"),
  };
}

export function firstFailure(settings: readonly Pick<ChatSetting, "change">[]): string | null {
  for (const setting of settings) {
    if (setting.change.kind === "failed") {
      return setting.change.message;
    }
  }

  return null;
}
