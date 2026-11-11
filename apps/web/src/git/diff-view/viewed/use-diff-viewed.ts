import { useState } from "react";

import type { DiffFile } from "../../../contract/git/git-contract.ts";
import { deviceStorage } from "../../../settings/device-storage.ts";
import { readKey, writeKey } from "../../../settings/device-setting-store.ts";
import {
  parseViewed,
  serializeViewed,
  withViewed,
} from "../../../pull-requests/review/viewed/pr-viewed.ts";
import {
  currentMarks,
  diffViewedKey,
  fileMark,
  sessionAt,
  type SessionMarks,
} from "./diff-viewed.ts";

export function useDiffViewed(
  conversationId: string,
  files: readonly DiffFile[],
  revision: number,
) {
  const key = diffViewedKey(conversationId);
  const [stored, setStored] = useState(() => parseViewed(readKey(deviceStorage(), key), ""));
  const [held, setHeld] = useState<SessionMarks>({ revision, marks: new Set() });
  const current = sessionAt(held, revision);
  const session = current.marks;

  if (current !== held) {
    setHeld(current);
  }

  const isViewed = (file: DiffFile) => {
    const id = fileMark(file);

    return id === null ? session.has(file) : stored.has(id);
  };

  function mark(file: DiffFile, on: boolean): void {
    const id = fileMark(file);

    if (id === null) {
      const marks = new Set([...session].filter((f) => f !== file));

      setHeld({ revision, marks: on ? marks.add(file) : marks });

      return;
    }

    const next = withViewed(currentMarks(stored, files), id, on);

    setStored(next);
    writeKey(deviceStorage(), key, serializeViewed("", next));
  }

  return { count: files.filter(isViewed).length, isViewed, mark };
}
