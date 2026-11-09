import { useRef, type RefObject } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { Block } from "../../contract/run/block-contract.ts";
import { resendUnsent } from "../resend-unsent.ts";
import type { ResendRewind } from "../resend-rewind.ts";
import { copyForResend, discardCopies } from "./resend-file-copy.ts";
import { keepingFilesRewind, type NewFiles } from "./resend-keep-files.ts";

/* file copies until a record holds them */
export function useResendCopies(
  block: Extract<Block, { kind: "user_text" }>,
  chat: string,
  attempt: RefObject<number>,
  newFiles: NewFiles,
) {
  const session = useAppSession();
  const copies = useRef<string[]>([]);
  const keepingFiles: ResendRewind = (...args) => {
    const mine = attempt.current;

    return keepingFilesRewind({
      api: session.api,
      unsent: resendUnsent,
      chat,
      copies,
      newFiles,
      cancelled: () => attempt.current !== mine,
      discard: (ids) => discardCopies(session.api, ids),
      imagesAsFiles: block.attachments?.some((file) => file.as_file === true) ?? false,
    })(...args);
  };

  async function keepFiles(mine: number): Promise<string | null> {
    const files = block.attachments ?? [];

    if (files.length === 0 || copies.current.length > 0) {
      return null;
    }

    const copied = await copyForResend(session.api, chat, files, session.reportUnauthorized);

    if (copied.kind === "failed") {
      return copied.message;
    }

    if (attempt.current === mine) {
      copies.current = copied.ids;
    } else {
      await discardCopies(session.api, copied.ids);
    }

    return null;
  }

  function dropCopies(): void {
    void discardCopies(session.api, copies.current);
    copies.current = [];
  }

  return { dropCopies, keepingFiles, keepFiles };
}
