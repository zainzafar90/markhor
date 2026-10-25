import { DEFAULT_MODEL } from "./model-choices.ts";
import { sendModel, type ModelChange } from "./model-change.ts";
import { useChatSetting } from "./use-chat-setting.ts";

export type ChatModel = {
  shown: string;
  change: ModelChange;
  send: string | null;
  choose(model: string): void;
};

/* saved: the list's value, null until loaded */
export function useChatModel(conversationId: string, saved: string | null): ChatModel {
  const setting = useChatSetting(conversationId, "default_model", saved, DEFAULT_MODEL);

  return { ...setting, send: sendModel(saved, setting.change) };
}
