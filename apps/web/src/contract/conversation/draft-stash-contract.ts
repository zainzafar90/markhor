import { readExact, readUuid, type Reader } from "../contract-reader.ts";

/* client-chosen id, so a retried save dedupes */
export type SaveStash = { stash_id: string; text: string };

/* preview only; the text comes back on take */
export type StashSummary = { stash_id: string; preview: string; bytes: number; saved_at: string };

/* newest first */
export type StashList = { environment_id: string; entries: StashSummary[]; limit: number };

export type StashSaved = {
  environment_id: string;
  entry: StashSummary;
  dropped: StashSummary | null;
};

export type StashTaken = { environment_id: string; stash_id: string; text: string };

function readSummary(value: unknown, path: string): StashSummary {
  const entry = readExact(value, path, ["stash_id", "preview", "bytes", "saved_at"]);

  return {
    stash_id: readUuid(entry, "stash_id"),
    preview: entry.str("preview"),
    bytes: entry.uint("bytes"),
    saved_at: entry.str("saved_at"),
  };
}

function readNullableSummary(reader: Reader, key: string): StashSummary | null {
  const value = reader.raw(key);

  return value === null ? null : readSummary(value, `${reader.path}.${key}`);
}

export function readSaveStash(value: unknown): SaveStash {
  const body = readExact(value, "stash_save", ["stash_id", "text"]);

  return { stash_id: readUuid(body, "stash_id"), text: body.str("text") };
}

export function readStashList(value: unknown): StashList {
  const reply = readExact(value, "stash", ["environment_id", "entries", "limit"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    entries: reply
      .list("entries")
      .map((item, index) => readSummary(item, `stash.entries[${index}]`)),
    limit: reply.uint("limit"),
  };
}

export function readStashSaved(value: unknown): StashSaved {
  const reply = readExact(value, "stash_saved", ["environment_id", "entry", "dropped"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    entry: readSummary(reply.raw("entry"), "stash_saved.entry"),
    dropped: readNullableSummary(reply, "dropped"),
  };
}

export function readStashTaken(value: unknown): StashTaken {
  const reply = readExact(value, "stash_taken", ["environment_id", "stash_id", "text"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    stash_id: readUuid(reply, "stash_id"),
    text: reply.str("text"),
  };
}
