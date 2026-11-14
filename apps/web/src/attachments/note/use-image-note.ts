import type { Harness } from "../../contract/agent/harness-contract.ts";
import type { ConversationSummary } from "../../contract/conversation/conversation-contract.ts";
import { imageInput } from "../../models/model-choices.ts";
import { useModelList } from "../../models/use-model-list.ts";
import { useImagesAsFiles } from "../images-choice/images-as-files-choice.ts";
import { imageSendNote } from "./image-send-note.ts";

/* cached models only: listing spawns agents */
export function useImageNote(input: {
  conversationId: string;
  harness: Harness | null;
  summary: Pick<ConversationSummary, "acp_agent"> | null;
  model: string;
}): { asFiles: boolean; note: string | null } {
  const [asFiles] = useImagesAsFiles(input.conversationId);
  const { list } = useModelList(input.harness ?? "claude", false, input.summary?.acp_agent ?? null);

  return { asFiles, note: imageSendNote(imageInput(list, input.model), asFiles) };
}
