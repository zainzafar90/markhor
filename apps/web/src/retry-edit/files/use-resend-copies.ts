import { useRef, type RefObject } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { Block } from "../../contract/run/block-contract.ts";
import { filesTaken, resendRewind, surelyNotDone, type ResendRewind } from "../resend-rewind.ts";
import { resendUnsent } from "../resend-unsent.ts";
import { blockedFiles, filesToSend, type EditFiles } from "./resend-edit-files.ts";
import { copyForResend, discardCopies } from "./resend-file-copy.ts";

/* file copies until a record holds them */
export function useResendCopies(
  block: Extract<Block, { kind: "user_text" }>,
  chat: string,
  attempt: RefObject<number>,
  newFiles: { gate(): EditFiles; sent(ids: readonly string[]): void },
) {
  const session = useAppSession();
  const copies = useRef<string[]>([]);
  const keepingFiles: ResendRewind = async (request, text, sendId, original) => {
    const gate = text === null ? null : newFiles.gate();

    /* uploads may have started during the preview */
    if (gate?.kind === "blocked") {
      return blockedFiles(gate.message);
    }

    const mine = copies.current;
    const keeping = resendRewind(
      {
        api: session.api,
        unsent: resendUnsent,
        held: () => {
          copies.current = [];
        },
      },
      chat,
    );
    const fresh = gate?.ids ?? [];
    const result = await keeping(request, text, sendId, original, filesToSend(mine, fresh, text), {
      imagesAsFiles: block.attachments?.some((file) => file.as_file === true) ?? false,
    });

    /* refused: copies are ours again */
    if (surelyNotDone(result) && copies.current.length === 0) {
      copies.current = mine;
    }

    if (filesTaken(result) && text !== null) {
      newFiles.sent(fresh);
    }

    return result;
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
