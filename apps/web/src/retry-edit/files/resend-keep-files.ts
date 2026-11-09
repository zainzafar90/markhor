import type { ApiResult } from "../../api/api-result.ts";
import type { StagedSave } from "../../attachments/attachment-draft.ts";
import type { Tile } from "../../attachments/attachment-tile.ts";
import { readyRefs } from "../../attachments/staging/staging-tiles.ts";
import type { RewindReply } from "../../contract/transfer/rewind-reply-contract.ts";
import type { RewindApi } from "../../rewind/rewind-api.ts";
import { resendRewind, surelyNotDone, type ResendRewind } from "../resend-rewind.ts";
import type { UnsentStore } from "../resend-unsent-store.ts";
import { blockedFiles, filesToSend, type EditFiles } from "./resend-edit-files.ts";

export type NewFiles = {
  gate(): EditFiles;
  /* the intent record owns them now */
  take(ids: readonly string[]): Tile[];
  restore(tiles: readonly Tile[]): StagedSave;
};

type KeepDeps = {
  api: Pick<RewindApi, "rewind">;
  unsent: Pick<UnsentStore, "begin" | "remove">;
  chat: string;
  copies: { current: string[] };
  newFiles: NewFiles;
  /* the edit was closed while the request waited */
  cancelled(): boolean;
  discard(ids: readonly string[]): Promise<void>;
  imagesAsFiles: boolean;
};

/* true: intent no longer needed */
function restoreRefused(
  deps: KeepDeps,
  taken: readonly Tile[],
  copies: readonly string[],
): boolean {
  if (deps.cancelled()) {
    void deps.discard([...copies, ...readyRefs(taken).map((ref) => ref.attachment_id)]);

    return true;
  }

  const saved = deps.newFiles.restore(taken);

  if (saved.kind === "failed") {
    console.error("markhor: could not keep edit files staged", saved.error);
    /* the kept intent still owns them */
    deps.newFiles.take(readyRefs(taken).map((ref) => ref.attachment_id));
  }

  return saved.kind === "saved";
}

/* files move to the intent once saved */
export function keepingFilesRewind(deps: KeepDeps): ResendRewind {
  const { copies, newFiles } = deps;

  return async (request, text, sendId, original) => {
    const gate = text === null ? null : newFiles.gate();

    /* uploads may have started during the preview */
    if (gate?.kind === "blocked") {
      return blockedFiles(gate.message);
    }

    const mine = copies.current;
    const fresh = gate?.ids ?? [];
    let taken: Tile[] = [];
    let intentOwns = false;
    const keeping = resendRewind(
      {
        api: deps.api,
        unsent: deps.unsent,
        held: () => {
          copies.current = [];
          taken = newFiles.take(fresh);
        },
        refused: () => {
          const done = restoreRefused(deps, taken, mine);

          intentOwns = !done;

          return done;
        },
      },
      deps.chat,
    );
    const result: ApiResult<RewindReply> = await keeping(
      request,
      text,
      sendId,
      original,
      filesToSend(mine, fresh, text),
      { imagesAsFiles: deps.imagesAsFiles },
    );

    /* refused: files return unless cancelled or kept */
    if (surelyNotDone(result) && !deps.cancelled() && !intentOwns && copies.current.length === 0) {
      copies.current = mine;
    }

    return result;
  };
}
