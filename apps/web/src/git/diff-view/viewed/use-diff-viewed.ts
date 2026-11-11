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
  const marks = currentMarks(stored, files);

  function mark(file: DiffFile, on: boolean): void {
    const next = withViewed(marks, fileMark(file), on);

    setStored(next);
    writeKey(deviceStorage(), key, serializeViewed("", next));
  }

  return {
    count: files.filter((file) => marks.has(fileMark(file))).length,
    isViewed: (file: DiffFile) => marks.has(fileMark(file)),
    mark,
  };
}
