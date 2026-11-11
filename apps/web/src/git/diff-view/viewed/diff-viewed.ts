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

function patchFingerprint(file: DiffFile): string {
  const { patch } = file;

  if (patch.kind === "text") {
    return `${patch.text.length}.${hashText(patch.text)}`;
  }

  return patch.kind === "binary" ? "binary" : `big.${patch.bytes}`;
}

export function fileMark(file: DiffFile): string {
  return `${file.path}\0${file.status}\0${patchFingerprint(file)}`;
}

export function currentMarks(marks: ReadonlySet<string>, files: readonly DiffFile[]): Set<string> {
  const live = new Set(files.map(fileMark));

  return new Set([...marks].filter((mark) => live.has(mark)));
}
