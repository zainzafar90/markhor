import { uuidV7 } from "../api/uuid-v7.ts";
import type { CreateChatGroup, GroupPlacement } from "../contract/chat-group-request-contract.ts";
import { permissionFor } from "./fan-out-rules.ts";
import type { FanOutTarget } from "./fan-out-target.ts";

export type FanOutIds = {
  groupId: string;
  targets: { conversationId: string; commandId: string }[];
};

export type FanOutDraft = {
  text: string;
  projectId: string | null;
  placement: GroupPlacement;
  targets: readonly FanOutTarget[];
  attachments: readonly string[];
  imagesAsFiles: boolean;
  base?: string | null;
};

/* target 0 is the open chat; the rest are new */
export function newFanOutIds(
  openChatId: string,
  count: number,
  mint: () => string = uuidV7,
): FanOutIds {
  return {
    groupId: mint(),
    targets: Array.from({ length: count }, (_, index) => ({
      conversationId: index === 0 ? openChatId : mint(),
      commandId: mint(),
    })),
  };
}

function idsAt(ids: FanOutIds, index: number): FanOutIds["targets"][number] {
  const found = ids.targets[index];

  if (found === undefined) {
    throw new Error(`fan-out: no ids minted for target ${index}`);
  }

  return found;
}

export function buildGroupRequest(ids: FanOutIds, draft: FanOutDraft): CreateChatGroup {
  return {
    group_id: ids.groupId,
    text: draft.text,
    project_id: draft.projectId,
    placement: draft.placement,
    targets: draft.targets.map((target, index) => ({
      conversation_id: idsAt(ids, index).conversationId,
      command_id: idsAt(ids, index).commandId,
      harness: target.harness,
      model: target.model,
      effort: target.effort,
      permission_mode: permissionFor(target.harness, draft.placement),
    })),
    ...(draft.attachments.length > 0 && { attachments: [...draft.attachments] }),
    ...(draft.imagesAsFiles && { images_as_files: true }),
    ...(draft.placement === "worktree" && draft.base && { base: draft.base }),
  };
}
