/* ported from T3 Code (MIT): apps/web/src/components/chat/queuedMessageEdit.ts */
import { failureMessage } from "../../api/markhor-api.ts";
import type { AttachmentApi } from "../../attachments/attachment-api.ts";

type CopyApi = Pick<AttachmentApi, "copyAttachment" | "removeAttachment">;

type CopyResult = { kind: "copied"; ids: string[] } | { kind: "failed"; message: string };

/* copies are claimable; originals stay put */
export async function copyForResend(
  api: CopyApi,
  /* the chat that will send the copies */
  chat: string,
  files: readonly { attachment_id: string; name: string }[],
  onUnauthorized: () => void,
): Promise<CopyResult> {
  const ids: string[] = [];

  for (const file of files) {
    const copied = await api.copyAttachment(file.attachment_id, chat);

    if (copied.kind !== "ok") {
      await discardCopies(api, ids);

      return {
        kind: "failed",
        message: `Could not keep ${file.name}. ${failureMessage(copied, onUnauthorized)}`,
      };
    }

    ids.push(copied.value.attachment.attachment_id);
  }

  return { kind: "copied", ids };
}

export async function discardCopies(
  api: Pick<AttachmentApi, "removeAttachment">,
  ids: readonly string[],
): Promise<void> {
  for (const id of ids) {
    const removed = await api.removeAttachment(id);

    if (removed.kind !== "ok") {
      console.warn("markhor: unused file copy not removed", { id, result: removed.kind });
    }
  }
}
