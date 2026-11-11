import { useMemo, useState } from "react";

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
  const markOf = useMemo(() => new Map(files.map((file) => [file, fileMark(file)])), [files]);
  const isViewed = (file: DiffFile) => stored.has(markOf.get(file) ?? fileMark(file));

  function mark(file: DiffFile, on: boolean): void {
    const next = withViewed(currentMarks(stored, files), markOf.get(file) ?? fileMark(file), on);

    setStored(next);
    writeKey(deviceStorage(), key, serializeViewed("", next));
  }

  return { count: files.filter(isViewed).length, isViewed, mark };
}
