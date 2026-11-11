import type { DiffFile } from "../../../contract/git/git-contract.ts";

export function diffViewedKey(conversationId: string): string {
  return `markhor.diff-viewed.${conversationId}`;
}

function hashText(text: string): string {
  let hash = 5381;

  for (let index = 0; index < text.length; index += 1) {
    hash = ((hash << 5) + hash + text.charCodeAt(index)) | 0;
  }

  return (hash >>> 0).toString(36);
}

/* null: no content identity, never persisted */
export function fileMark(file: DiffFile): string | null {
  const { patch } = file;

  if (patch.kind !== "text") {
    return null;
  }

  return `${file.path}\0${file.status}\0${patch.text.length}.${hashText(patch.text)}`;
}

export function currentMarks(marks: ReadonlySet<string>, files: readonly DiffFile[]): Set<string> {
  const live = new Set(files.flatMap((file) => fileMark(file) ?? []));

  return new Set([...marks].filter((mark) => live.has(mark)));
}

export type SessionMarks = { revision: number; marks: ReadonlySet<DiffFile> };

/* binary marks last one fetch revision */
export function sessionAt(state: SessionMarks, revision: number): SessionMarks {
  return state.revision === revision ? state : { revision, marks: new Set() };
}
