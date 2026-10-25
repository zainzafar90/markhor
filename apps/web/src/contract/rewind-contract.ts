import { readPaths, readRestoreFiles, type RestoreFile } from "./checkpoint-contract.ts";
import { readConversationCreatedReply } from "./conversation-contract.ts";
import type { ConversationCreatedReply } from "./conversation-contract.ts";
import { fail, readExact, readTag, readUuid } from "./contract-reader.ts";

export type ChatChoice = { state: "available" } | { state: "unavailable"; reason: string };

export type FilesChoice =
  | { state: "available"; files: RestoreFile[]; skipped: string[] }
  | { state: "unavailable"; reason: string };

export type RewindPreview = {
  environment_id: string;
  run_id: string;
  ordinal: number;
  /* turns that fold away, this one included */
  turns: number;
  chat: ChatChoice;
  files: FilesChoice;
};

export type RewindRequest = {
  command_id: string;
  block_id: string;
  /* ordinal of the newest user message the client shows */
  expected: number;
  /* ticked paths to put back; absent: chat only */
  files?: string[];
};

export type RewindState = {
  rewind_id: string;
  from_ordinal: number;
  turns: number;
  files_restored: number;
  /* offered until the next turn starts */
  undoable: boolean;
};

export type RewindReply = {
  environment_id: string;
  replayed: boolean;
  state: RewindState;
  /* the message to put back in the composer */
  text: string;
};

export type RewindStateReply = { environment_id: string; rewind: RewindState | null };

export type RewindUndone = {
  environment_id: string;
  replayed: boolean;
  rewind_id: string;
  files_restored: number;
};

export type ForkRequest = { conversation_id: string; block_id: string };

export type ForkReply = {
  environment_id: string;
  replayed: boolean;
  created: ConversationCreatedReply;
  source_conversation_id: string;
  copied: number;
  /* only the last blocks were copied; the seam links back */
  truncated: boolean;
};

export function readRewindPreviewRequest(value: unknown): { block_id: string } {
  return { block_id: readExact(value, "rewind_preview_request", ["block_id"]).str("block_id") };
}

function readChat(value: unknown, path: string): ChatChoice {
  const tag = readTag(value, path, "state");

  if (tag === "available") {
    readExact(value, path, ["state"]);

    return { state: "available" };
  }

  if (tag === "unavailable") {
    return {
      state: "unavailable",
      reason: readExact(value, path, ["state", "reason"]).str("reason"),
    };
  }

  return fail(`${path}.state`, `unknown state "${tag}"`);
}

function readFiles(value: unknown, path: string): FilesChoice {
  const tag = readTag(value, path, "state");

  if (tag === "unavailable") {
    return {
      state: "unavailable",
      reason: readExact(value, path, ["state", "reason"]).str("reason"),
    };
  }

  if (tag !== "available") {
    return fail(`${path}.state`, `unknown state "${tag}"`);
  }

  const full = readExact(value, path, ["state", "files", "skipped"]);

  return {
    state: "available",
    files: readRestoreFiles(full.list("files"), `${path}.files`),
    skipped: readPaths(full.list("skipped"), `${path}.skipped`),
  };
}

export function readRewindPreview(value: unknown): RewindPreview {
  const preview = readExact(value, "rewind_preview", [
    "environment_id",
    "run_id",
    "ordinal",
    "turns",
    "chat",
    "files",
  ]);

  return {
    environment_id: readUuid(preview, "environment_id"),
    run_id: readUuid(preview, "run_id"),
    ordinal: preview.uint("ordinal"),
    turns: preview.uint("turns"),
    chat: readChat(preview.raw("chat"), "rewind_preview.chat"),
    files: readFiles(preview.raw("files"), "rewind_preview.files"),
  };
}

export function readRewindRequest(value: unknown): RewindRequest {
  const request = readExact(
    value,
    "rewind_request",
    ["command_id", "block_id", "expected"],
    ["files"],
  );
  const files = request.raw("files") === undefined ? undefined : request.list("files");

  return {
    command_id: readUuid(request, "command_id"),
    block_id: request.str("block_id"),
    expected: request.uint("expected"),
    ...(files !== undefined && { files: readPaths(files, "rewind_request.files") }),
  };
}

export function readRewindState(value: unknown, path: string): RewindState {
  const state = readExact(value, path, [
    "rewind_id",
    "from_ordinal",
    "turns",
    "files_restored",
    "undoable",
  ]);

  return {
    rewind_id: readUuid(state, "rewind_id"),
    from_ordinal: state.uint("from_ordinal"),
    turns: state.uint("turns"),
    files_restored: state.uint("files_restored"),
    undoable: state.bool("undoable"),
  };
}

export function readRewindReply(value: unknown): RewindReply {
  const reply = readExact(value, "rewind", ["environment_id", "replayed", "state", "text"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    state: readRewindState(reply.raw("state"), "rewind.state"),
    text: reply.str("text"),
  };
}

export function readRewindStateReply(value: unknown): RewindStateReply {
  const reply = readExact(value, "rewind_state", ["environment_id", "rewind"]);
  const state = reply.raw("rewind");

  return {
    environment_id: readUuid(reply, "environment_id"),
    rewind: state === null ? null : readRewindState(state, "rewind_state.rewind"),
  };
}

export function readUndoRewindRequest(value: unknown): Record<string, never> {
  readExact(value, "undo_rewind_request", []);

  return {};
}

export function readRewindUndone(value: unknown): RewindUndone {
  const reply = readExact(value, "rewind_undone", [
    "environment_id",
    "replayed",
    "rewind_id",
    "files_restored",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    rewind_id: readUuid(reply, "rewind_id"),
    files_restored: reply.uint("files_restored"),
  };
}

export function readForkRequest(value: unknown): ForkRequest {
  const request = readExact(value, "fork_request", ["conversation_id", "block_id"]);

  return {
    conversation_id: readUuid(request, "conversation_id"),
    block_id: request.str("block_id"),
  };
}

export function readForkReply(value: unknown): ForkReply {
  const reply = readExact(value, "fork", [
    "environment_id",
    "replayed",
    "created",
    "source_conversation_id",
    "copied",
    "truncated",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    created: readConversationCreatedReply(reply.raw("created")),
    source_conversation_id: readUuid(reply, "source_conversation_id"),
    copied: reply.uint("copied"),
    truncated: reply.bool("truncated"),
  };
}
