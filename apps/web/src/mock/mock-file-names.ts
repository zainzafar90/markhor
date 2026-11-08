import type { FileEditorApi } from "../file-editor/file-editor-api.ts";
import { mockFolderFiles } from "./mock-files.ts";
import { fileStore, mockHash, storeKey } from "./mock-file-store.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

type Names = Pick<FileEditorApi, "createFile" | "renameFile">;

export function mockFileNames(journal: MockJournal, write: Run): Names {
  const env = journal.environmentId;

  function listing(chatId: string): string[] | null {
    const chat = journal.conversations.get(chatId);

    if (!chat) {
      return null;
    }

    const store = fileStore(journal);
    const names = store.listings.get(chatId) ?? [...mockFolderFiles(chat.projectId !== null)];

    store.listings.set(chatId, names);

    return names;
  }

  return {
    createFile: (chatId, request) =>
      write(() => {
        const names = listing(chatId);

        if (names === null) {
          return rejection(journal, "not_found", "conversation not found");
        }

        if (!fileStore(journal).editsEnabled) {
          return rejection(journal, "unsupported", "file edits are turned off for this server");
        }

        if (names.includes(request.path)) {
          return rejection(journal, "path_exists", "a file with that name already exists");
        }

        names.push(request.path);
        names.sort();
        fileStore(journal).texts.set(storeKey(chatId, request.path), "");

        return ok(200, { environment_id: env, path: request.path, hash: mockHash(""), size: 0 });
      }),
    renameFile: (chatId, request) =>
      write(() => {
        const names = listing(chatId);
        const store = fileStore(journal);

        if (names === null) {
          return rejection(journal, "not_found", "conversation not found");
        }

        if (!store.editsEnabled) {
          return rejection(journal, "unsupported", "file edits are turned off for this server");
        }

        if (!names.includes(request.from)) {
          return rejection(journal, "path_not_found", "no file at that path");
        }

        if (names.includes(request.to)) {
          return rejection(journal, "path_exists", "a file with that name already exists");
        }

        const from = storeKey(chatId, request.from);
        const text = store.texts.get(from);

        names.splice(names.indexOf(request.from), 1, request.to);
        names.sort();
        store.texts.delete(from);

        if (text !== undefined) {
          store.texts.set(storeKey(chatId, request.to), text);
        }

        return ok(200, { environment_id: env, from: request.from, to: request.to });
      }),
  };
}
