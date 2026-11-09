import { uuidV7 } from "../api/uuid-v7.ts";
import type {
  CreateChatGroup,
  GroupPlacement,
} from "../contract/conversation/chat-group-request-contract.ts";
import { permissionFor } from "./chat-group-rules.ts";
import type { ChatGroupTarget } from "./chat-group-target.ts";

type ChatGroupIds = {
  groupId: string;
  targets: { conversationId: string; commandId: string }[];
};

export type ChatGroupDraft = {
  text: string;
  projectId: string | null;
  placement: GroupPlacement;
  targets: readonly ChatGroupTarget[];
  attachments: readonly string[];
  imagesAsFiles: boolean;
  base?: string | null;
};

/* target 0 is open chat unless out */
export function newChatGroupIds(
  openChatId: string | null,
  count: number,
  mint: () => string = uuidV7,
): ChatGroupIds {
  return {
    groupId: mint(),
    targets: Array.from({ length: count }, (_, index) => ({
      conversationId: index === 0 && openChatId !== null ? openChatId : mint(),
      commandId: mint(),
    })),
  };
}

function idsAt(ids: ChatGroupIds, index: number): ChatGroupIds["targets"][number] {
  const found = ids.targets[index];

  if (found === undefined) {
    throw new Error(`chat-group: no ids minted for target ${index}`);
  }

  return found;
}

export function buildGroupRequest(ids: ChatGroupIds, draft: ChatGroupDraft): CreateChatGroup {
  return {
    group_id: ids.groupId,
    text: draft.text,
    project_id: draft.projectId,
    placement: draft.placement,
    targets: draft.targets.map((target, index) => ({
      conversation_id: idsAt(ids, index).conversationId,
      command_id: idsAt(ids, index).commandId,
      harness: target.harness,
      ...(target.acpAgent !== undefined && { acp_agent: target.acpAgent }),
      model: target.model,
      effort: target.effort,
      permission_mode: permissionFor(target.harness, draft.placement),
    })),
    ...(draft.attachments.length > 0 && { attachments: [...draft.attachments] }),
    ...(draft.imagesAsFiles && { images_as_files: true }),
    ...(draft.placement === "worktree" && draft.base && { base: draft.base }),
  };
}
