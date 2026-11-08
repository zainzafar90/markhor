import { failureMessage } from "../../api/markhor-api.ts";
import type { AttachmentApi } from "../../attachments/attachment-api.ts";
import type { AttachmentStaging } from "../../attachments/attachment-staging.ts";
import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";

export type Restored = { kind: "restored" } | { kind: "failed"; message: string };

/* all or none */
export async function restoreFiles(
  api: Pick<AttachmentApi, "attachmentStatus">,
  staging: Pick<AttachmentStaging, "adopt">,
  chat: string,
  ids: readonly string[],
  onUnauthorized: () => void,
): Promise<Restored> {
  const refs: AttachmentRef[] = [];

  for (const id of ids) {
    const found = await api.attachmentStatus(id);

    if (found.kind !== "ok") {
      return { kind: "failed", message: failureMessage(found, onUnauthorized) };
    }

    refs.push(found.value.attachment);
  }

  if (staging.adopt(chat, refs).kind === "failed") {
    return { kind: "failed", message: "This browser could not keep the files." };
  }

  return { kind: "restored" };
}
