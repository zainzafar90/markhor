import { useEffect, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useConversations } from "../conversations/use-conversations.ts";
import { fileLanguage } from "../files/file-items.ts";
import { FLASH_MS, useFlash } from "../markdown/use-flash.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import "../styles/file-editor.css";
import { FileEditorBar } from "./file-editor-bar.tsx";
import { FileEditorConflict } from "./file-editor-conflict.tsx";
import { draftKey } from "./file-editor-draft.ts";
import { isSaveKey } from "./file-editor-keys.ts";
import { holdLeave } from "./file-editor-leave.ts";
import { FileEditorNotices } from "./file-editor-notices.tsx";
import { canSave, isDirty, type SaveBase } from "./file-editor-model.ts";
import { FileEditorSurface } from "./file-editor-surface.tsx";
import { useFileDraft } from "./use-file-draft.ts";
import { useFileEditor } from "./use-file-editor.ts";
import { useLatest } from "../ui/use-latest.ts";

/* wrapping a huge file costs every key */
const WRAP_LIMIT_CHARS = 200_000;

export type FileEditorPanelProps = {
  conversationId: string;
  path: string;
  disk: SaveBase;
  initialScroll: number;
  onExit(): void;
};

function useUnloadGuard(dirty: boolean): void {
  useEffect(() => {
    if (!dirty) {
      return;
    }

    const guard = (event: BeforeUnloadEvent): void => event.preventDefault();

    window.addEventListener("beforeunload", guard);

    return () => window.removeEventListener("beforeunload", guard);
  }, [dirty]);
}

function useSaveShortcut(save: () => void): void {
  const run = useLatest(save);
  const { bindings } = useShortcutBindings();

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (isSaveKey(event, bindings)) {
        event.preventDefault();
        run.current();
      }
    };

    window.addEventListener("keydown", listener);

    return () => window.removeEventListener("keydown", listener);
  }, [run, bindings]);
}

function useRunActive(conversationId: string): boolean {
  const chats = useConversations();

  return chats.data?.find((chat) => chat.conversation_id === conversationId)?.status === "running";
}

export function FileEditorPanel(props: FileEditorPanelProps): ReactElement {
  const { conversationId, path } = props;
  const session = useAppSession();
  const model = useFileEditor({ session, conversationId, path }, props.disk);
  const { state } = model;
  const draft = useFileDraft(draftKey(session.environment.key, conversationId, path), state);
  const [wrap, setWrap] = useState(props.disk.text.length <= WRAP_LIMIT_CHARS);
  const [saved, flashSaved] = useFlash<true>();
  const [asking, setAsking] = useState<((leave: boolean) => void) | null>(null);
  const latest = useLatest(state);
  const dirty = isDirty(state);
  const running = useRunActive(conversationId);

  useUnloadGuard(dirty);

  useEffect(
    () =>
      holdLeave({
        dirty: () => isDirty(latest.current),
        ask: () => new Promise((resolve) => setAsking(() => resolve)),
      }),
    [latest],
  );

  async function save(overwrite: boolean): Promise<boolean> {
    const landed = await model.save(overwrite);

    if (landed) {
      flashSaved(true, FLASH_MS);
    }

    return landed;
  }

  function answer(leave: boolean): void {
    asking?.(leave);
    setAsking(null);
  }

  function done(): void {
    if (!dirty) {
      props.onExit();

      return;
    }

    setAsking(() => (leave: boolean) => {
      if (leave) {
        props.onExit();
      }
    });
  }

  const trySave = (): void => {
    if (canSave(state)) {
      void save(false);
    }
  };

  useSaveShortcut(trySave);

  return (
    <>
      <FileEditorBar
        dirty={dirty}
        canSave={canSave(state)}
        saving={state.phase.kind === "saving"}
        saved={saved === true}
        wrap={wrap}
        onWrap={() => setWrap(!wrap)}
        onSave={trySave}
        onDone={done}
      />
      <FileEditorNotices
        running={running}
        failure={state.phase.kind === "failed" ? state.phase.message : null}
        offer={draft.offer}
        asking={asking !== null}
        onRestore={(text, fileChanged) => {
          model.dispatch({ type: "restored", text, fileChanged });
          draft.dismiss();
        }}
        onDismissOffer={draft.dismiss}
        onSaveFirst={async () => {
          answer(await save(false));
        }}
        onDiscard={() => {
          draft.discard();
          answer(true);
        }}
        onKeep={() => answer(false)}
      />
      {state.phase.kind === "conflict" && (
        <FileEditorConflict
          kind="conflict"
          disk={state.disk}
          mine={state.draft}
          busy={false}
          onReload={() => void model.reload()}
          onOverwrite={() => void save(true)}
        />
      )}
      {state.phase.kind !== "conflict" && state.disk !== null && (
        <FileEditorConflict
          kind="changed"
          disk={state.disk}
          mine={state.draft}
          busy={state.phase.kind === "saving"}
          onReload={() => void model.reload()}
          onOverwrite={() => void save(true)}
        />
      )}
      <FileEditorSurface
        path={path}
        value={state.draft}
        language={fileLanguage(path)}
        wrap={wrap}
        initialScroll={props.initialScroll}
        onChange={model.type}
        onExit={done}
      />
    </>
  );
}
