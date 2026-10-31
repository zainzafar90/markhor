import type {
  PrDraft,
  PrDraftBody,
  PrDraftKind,
} from "../../contract/git/pull-request-draft-contract.ts";

/* a draft is saved at most once per this long while typing */
export const DRAFT_SAVE_MS = 2_000;

export function emptyDraft(kind: PrDraftKind, threadId: string | null): PrDraftBody {
  return { kind, thread_id: threadId, text: "", verdict: null, head: null, line_comments: [] };
}

/* nothing to keep: the server row is dropped instead of saved */
export function isEmptyDraft(draft: PrDraftBody): boolean {
  return draft.text.trim() === "" && draft.line_comments.length === 0 && draft.verdict === null;
}

export function findDraft(
  drafts: readonly PrDraft[],
  kind: PrDraftKind,
  threadId: string | null,
): PrDraftBody | null {
  const found = drafts.find(
    (each) => each.draft.kind === kind && each.draft.thread_id === threadId,
  );

  return found?.draft ?? null;
}

export function findRevision(
  drafts: readonly PrDraft[],
  kind: PrDraftKind,
  threadId: string | null,
): number | null {
  const found = drafts.find(
    (each) => each.draft.kind === kind && each.draft.thread_id === threadId,
  );

  return found?.revision ?? null;
}

/* one timer per draft; a new edit moves it, flush runs it now */
export function createSaveTimer(
  save: () => void,
  ms: number,
): { touch(): void; flush(): void; cancel(): void } {
  let handle: ReturnType<typeof setTimeout> | null = null;

  function cancel(): void {
    if (handle !== null) {
      clearTimeout(handle);
      handle = null;
    }
  }

  return {
    touch() {
      cancel();
      handle = setTimeout(() => {
        handle = null;
        save();
      }, ms);
    },
    flush() {
      if (handle !== null) {
        cancel();
        save();
      }
    },
    cancel,
  };
}

/* edits made after the send began are not the sent revision: they stay */
export function editsAfterSend(editsNow: number, editsAtSend: number): boolean {
  return editsNow !== editsAtSend;
}

/* a draft being edited names the revision it was built on, not what a refresh brought */
export function displayedRevision(
  editing: boolean,
  builtOn: number | null,
  saved: number | null,
): number | null {
  return editing ? builtOn : saved;
}
