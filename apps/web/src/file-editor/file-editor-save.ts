import { failureMessage } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import type {
  FileWriteReply,
  FileWriteRequest,
} from "../contract/workspace/file-write-contract.ts";
import type { FileText } from "../contract/workspace/folder-files-contract.ts";

export type SaveDeps = {
  write(request: FileWriteRequest): Promise<ApiResult<FileWriteReply>>;
  read(): Promise<ApiResult<FileText>>;
  reportUnauthorized(): void;
};

export type SaveOutcome =
  | { kind: "saved"; hash: string }
  | { kind: "conflict" }
  | { kind: "failed"; message: string };

type Attempt = { path: string; draft: string; baseHash: string; overwrite: boolean };

const UNCONFIRMED =
  "Could not confirm whether the save landed. Check your connection, then save again.";

/* a lost reply may hide a write */
async function afterUnknown(deps: SaveDeps, attempt: Attempt): Promise<SaveOutcome> {
  const disk = await deps.read();

  if (disk.kind !== "ok" || disk.value.exact === null) {
    return { kind: "failed", message: UNCONFIRMED };
  }

  if (disk.value.text === attempt.draft) {
    return { kind: "saved", hash: disk.value.exact.hash };
  }

  if (disk.value.exact.hash === attempt.baseHash) {
    return { kind: "failed", message: "The save did not reach the server. Save again." };
  }

  return { kind: "conflict" };
}

export async function performSave(deps: SaveDeps, attempt: Attempt): Promise<SaveOutcome> {
  const result = await deps.write({
    path: attempt.path,
    text: attempt.draft,
    expected_hash: attempt.baseHash,
    overwrite_confirmed: attempt.overwrite,
  });

  switch (result.kind) {
    case "ok":
      return { kind: "saved", hash: result.value.hash };
    case "rejected":
      return result.error.error === "file_conflict"
        ? { kind: "conflict" }
        : { kind: "failed", message: failureMessage(result, deps.reportUnauthorized) };
    case "unknown":
      return afterUnknown(deps, attempt);
  }
}
