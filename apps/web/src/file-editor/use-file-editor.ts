import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useReducer } from "react";

import type { AppSession } from "../app/app-session.ts";
import { readKeysFor } from "../files/file-read-keys.ts";
import {
  editorReducer,
  startEditor,
  type EditorAction,
  type EditorState,
  type SaveBase,
} from "./file-editor-model.ts";
import { performSave, type SaveOutcome } from "./file-editor-save.ts";
import { useLatest } from "../ui/use-latest.ts";

type FileEditorModel = {
  state: EditorState;
  type(text: string): void;
  save(overwrite: boolean): Promise<boolean>;
  reload(): Promise<void>;
  dispatch(action: EditorAction): void;
};

type Target = { session: AppSession; conversationId: string; path: string };

async function readDisk(target: Target): Promise<SaveBase | null> {
  const result = await target.session.api.readFile(target.conversationId, target.path);

  if (result.kind !== "ok" || result.value.exact === null) {
    return null;
  }

  return {
    text: result.value.text,
    hash: result.value.exact.hash,
    writer: result.value.last_writer,
  };
}

export function useFileEditor(target: Target, disk: SaveBase): FileEditorModel {
  const { session, conversationId, path } = target;
  const client = useQueryClient();
  const [state, dispatch] = useReducer(editorReducer, disk, (first) => startEditor(first));
  const latest = useLatest(state);

  const { text: diskText, hash: diskHash } = disk;

  useEffect(() => {
    dispatch({ type: "disk_seen", disk: { text: diskText, hash: diskHash } });
  }, [diskText, diskHash]);

  async function conflicted(): Promise<void> {
    dispatch({ type: "conflict" });

    const now = await readDisk(target);

    if (now !== null) {
      dispatch({ type: "disk_seen", disk: now });
    }
  }

  function settle(outcome: SaveOutcome, sent: string): boolean {
    if (outcome.kind === "saved") {
      dispatch({ type: "saved", sent, hash: outcome.hash });

      for (const queryKey of readKeysFor(session.environment.key, conversationId, path, null)) {
        void client.invalidateQueries({ queryKey });
      }

      return true;
    }

    if (outcome.kind === "failed") {
      dispatch({ type: "failed", message: outcome.message });
    }

    return false;
  }

  async function save(overwrite: boolean): Promise<boolean> {
    const held = latest.current;

    dispatch({ type: "save_started" });

    const outcome = await performSave(
      {
        write: (request) => session.api.writeFile(conversationId, request),
        read: () => session.api.readFile(conversationId, path),
        reportUnauthorized: session.reportUnauthorized,
      },
      { path, draft: held.draft, baseHash: held.base.hash, overwrite },
    );

    if (outcome.kind === "conflict") {
      await conflicted();

      return false;
    }

    return settle(outcome, held.draft);
  }

  async function reload(): Promise<void> {
    const now = await readDisk(target);

    if (now === null) {
      dispatch({ type: "failed", message: "Could not read the file from the server." });

      return;
    }

    dispatch({ type: "reloaded", base: now });
  }

  return { state, type: (text) => dispatch({ type: "typed", text }), save, reload, dispatch };
}
