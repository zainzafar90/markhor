import { uuidV7 } from "../api/uuid-v7.ts";
import type { MockJournal } from "./mock-journal.ts";

export function shareMockUploads(
  journal: MockJournal,
  ids: readonly string[],
  toChat: string,
): string[] {
  return ids.map((id) => {
    const source = journal.uploads.get(id);

    if (source === undefined) {
      throw new Error(`mock: unknown upload ${id}`);
    }

    const copy = uuidV7();

    journal.uploads.set(copy, {
      ...source,
      conversationId: toChat,
      ref: { ...source.ref, attachment_id: copy },
      state: "ready",
    });

    return copy;
  });
}
