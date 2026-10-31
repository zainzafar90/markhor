import { MAX_FILE_BYTES } from "../contract/workspace/attachment-contract.ts";
import { classifyFile, imageOnlyName } from "./attachment-kind.ts";

/* longer pastes become a file; measured, not tuned */
export const LARGE_PASTE_CHARS = 20_000;

export const PASTED_TEXT_NAME = "pasted-text.txt";

export type PasteIntake =
  | { kind: "files"; files: File[] }
  | { kind: "text-file"; file: File }
  | { kind: "inline"; notice: string | null };

/* nameless clipboard images get a time name */
export function namedFiles(files: readonly File[], now: number): File[] {
  return files.map((file) => {
    const intake = classifyFile(file);

    if (intake.kind !== "image" || file.name.trim() !== "") {
      return file;
    }

    return new File([file], imageOnlyName("", intake.mime, now), {
      type: file.type,
      lastModified: file.lastModified,
    });
  });
}

/* each paste event decides alone */
export function pasteIntake(
  data: { files: readonly File[]; text: string },
  inline: boolean,
  now: number,
): PasteIntake {
  if (data.files.length > 0) {
    return { kind: "files", files: namedFiles(data.files, now) };
  }

  if (inline || data.text.length <= LARGE_PASTE_CHARS) {
    return { kind: "inline", notice: null };
  }

  const file = new File([data.text], PASTED_TEXT_NAME, { type: "text/plain" });

  if (file.size > MAX_FILE_BYTES) {
    return { kind: "inline", notice: "Too large to attach as a file, so it was pasted as text." };
  }

  return { kind: "text-file", file };
}

export function transferFiles(data: DataTransfer | null): File[] {
  if (data === null) {
    return [];
  }

  if (data.files.length > 0) {
    return [...data.files];
  }

  return [...data.items].flatMap((item) => (item.kind === "file" ? (item.getAsFile() ?? []) : []));
}

export function carriesFiles(data: DataTransfer | null): boolean {
  return data !== null && [...data.types].includes("Files");
}
