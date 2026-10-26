import type { ShareFile } from "./share-file.ts";

export type SaveOutcome =
  | { kind: "saved" }
  | { kind: "cancelled" }
  | { kind: "failed"; message: string };

/* long enough for the browser to finish writing the file */
const REVOKE_AFTER_MS = 60_000;

function asFile(file: ShareFile): File {
  return new File([file.text], file.name, { type: file.mime });
}

/* the user's own click; nothing is sent anywhere */
export function downloadShareFile(file: ShareFile): SaveOutcome {
  const url = URL.createObjectURL(new Blob([file.text], { type: file.mime }));
  const link = document.createElement("a");

  link.href = url;
  link.download = file.name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), REVOKE_AFTER_MS);

  return { kind: "saved" };
}

/* the system share sheet takes files only where the OS does */
export function canShareFile(file: ShareFile): boolean {
  return typeof navigator.canShare === "function" && navigator.canShare({ files: [asFile(file)] });
}

export async function shareFileSheet(file: ShareFile): Promise<SaveOutcome> {
  try {
    await navigator.share({ files: [asFile(file)], title: file.name });

    return { kind: "saved" };
  } catch (error) {
    if (error instanceof DOMException && error.name === "AbortError") {
      return { kind: "cancelled" };
    }

    const reason = error instanceof Error ? error.message : "unknown error";

    return { kind: "failed", message: `The share sheet refused the file (${reason}).` };
  }
}
