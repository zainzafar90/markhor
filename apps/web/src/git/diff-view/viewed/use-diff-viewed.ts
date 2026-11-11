import { useState } from "react";

import type { DiffFile } from "../../../contract/git/git-contract.ts";
import { deviceStorage } from "../../../settings/device-storage.ts";
import { readKey, writeKey } from "../../../settings/device-setting-store.ts";
import {
  parseViewed,
  serializeViewed,
  withViewed,
} from "../../../pull-requests/review/viewed/pr-viewed.ts";
import { currentMarks, diffViewedKey, fileMark } from "./diff-viewed.ts";

export function useDiffViewed(conversationId: string, files: readonly DiffFile[]) {
  const key = diffViewedKey(conversationId);
  const [stored, setStored] = useState(() => parseViewed(readKey(deviceStorage(), key), ""));
  const [session, setSession] = useState<ReadonlySet<DiffFile>>(new Set());
  const isViewed = (file: DiffFile) => {
    const id = fileMark(file);

    return id === null ? session.has(file) : stored.has(id);
  };

  function mark(file: DiffFile, on: boolean): void {
    const id = fileMark(file);

    if (id === null) {
      /* object identity ends on refetch */
      setSession((prev) => new Set(on ? [...prev, file] : [...prev].filter((f) => f !== file)));

      return;
    }

    const next = withViewed(currentMarks(stored, files), id, on);

    setStored(next);
    writeKey(deviceStorage(), key, serializeViewed("", next));
  }

  return { count: files.filter(isViewed).length, isViewed, mark };
}
