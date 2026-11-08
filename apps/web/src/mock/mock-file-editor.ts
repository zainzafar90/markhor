import type { ApiResult } from "../api/api-result.ts";
import type { FileEditorApi } from "../file-editor/file-editor-api.ts";
import { sample } from "./mock-files.ts";
import { mockFileNames } from "./mock-file-names.ts";
import { fileStore, mockHash, storeKey } from "./mock-file-store.ts";
import { emit, type MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

export function mockFileEditorApi(journal: MockJournal, read: Run, write: Run): FileEditorApi {
  const env = journal.environmentId;
  const edits = (): ApiResult<{ environment_id: string; enabled: boolean }> =>
    ok(200, { environment_id: env, enabled: fileStore(journal).editsEnabled });

  return {
    ...mockFileNames(journal, write),
    getFileEdits: () => read(edits),
    setFileEdits: (settings) =>
      write(() => {
        fileStore(journal).editsEnabled = settings.enabled;

        return edits();
      }),
    writeFile: (chatId, request) =>
      write(() => {
        const chat = journal.conversations.get(chatId);
        const store = fileStore(journal);

        if (!chat) {
          return rejection(journal, "not_found", "conversation not found");
        }

        if (!store.editsEnabled) {
          return rejection(journal, "unsupported", "file edits are turned off for this server");
        }

        const key = storeKey(chatId, request.path);
        const onDisk = store.texts.get(key) ?? sample(request.path);

        if (mockHash(onDisk) !== request.expected_hash && !request.overwrite_confirmed) {
          return rejection(
            journal,
            "file_conflict",
            "The file changed on disk since you opened it",
          );
        }

        store.texts.set(key, request.text);

        const saved = {
          path: request.path,
          hash: mockHash(request.text),
          size: request.text.length,
        };

        /* a save is not chat activity */
        const activity = chat.lastActivityAt;

        emit(journal, chat, { runId: null, commandId: null }, { type: "file.saved", data: saved });
        chat.lastActivityAt = activity;

        return ok(200, { environment_id: env, ...saved });
      }),
  };
}
