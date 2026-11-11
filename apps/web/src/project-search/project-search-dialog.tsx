import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useId, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import { AppSessionContext, useAppSession } from "../app/app-context.tsx";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { copyText } from "../ui/browser-copy.ts";
import { openFileInEditor } from "../file-links/editor-open.ts";
import { isTouchOnly } from "../file-links/touch-device.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import { useFolderListing } from "../files/use-folder-files.ts";
import { hasCommand } from "../find/find-keys.ts";
import { IS_MAC } from "../shortcuts/shortcut-platform.ts";
import type { WorkspaceIndex } from "../shell/use-workspace-index.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { ProjectSearchHead } from "./project-search-head.tsx";
import { moveTarget, resultKey, type OpenHow } from "./project-search-keys.ts";
import { ProjectSearchList } from "./project-search-list.tsx";
import { flatHits, searchScope, statusNote, whereLabel } from "./project-search-model.ts";
import { hitRoot, rootLookup, openLinked, runOpen } from "./project-search-open.ts";
import { useProjectSearch, useProjectSearchFiles } from "./use-project-search.ts";
import "../styles/project-search.css";

type ProjectSearchDialogProps = {
  envKey: string;
  conversationId: string;
  index: WorkspaceIndex;
  onOpenFile(path: string, line: number | null, rootId?: string): void;
  onClose(): void;
};

export function ProjectSearchDialog(props: ProjectSearchDialogProps): ReactElement {
  const session = sessionFor(useEnvironments(), props.envKey);

  if (session === null) {
    return (
      <ModalDialog title="Search the project" onClose={props.onClose}>
        <p className="form-error" role="alert">
          This server is no longer connected.
        </p>
      </ModalDialog>
    );
  }

  return (
    <AppSessionContext.Provider value={session}>
      <ScopedSearch {...props} />
    </AppSessionContext.Provider>
  );
}

function ScopedSearch(props: ProjectSearchDialogProps): ReactElement {
  const session = useAppSession();
  const client = useQueryClient();
  const dialog = useRef<HTMLDialogElement>(null);
  const unmounting = useRef(false);
  const listId = useId();
  const { view, setInput, retry } = useProjectSearch(props.envKey, props.conversationId);
  const [cursor, setCursor] = useState({ results: view.results, at: 0 });
  const [openNote, setOpenNote] = useState<string | null>(null);
  const hits = flatHits(view.results);
  const active = cursor.results === view.results && hits.length > 0 ? cursor.at : 0;
  const files = useProjectSearchFiles(props.conversationId, hits.length > 0);
  const current = hits[active];
  useFolderListing(props.conversationId, current?.rootId !== undefined, current?.rootId ?? null);
  const optionId = (at: number): string => `${listId}-option-${at}`;
  const results = view.results;
  const stale = view.status.kind === "waiting" || view.status.kind === "searching";
  const refused = view.status.kind === "rejected" || view.status.kind === "problem";
  const note =
    openNote === null ? statusNote(view) : { text: openNote, retry: false, error: false };

  useEffect(() => {
    const element = dialog.current;

    unmounting.current = false;
    element?.showModal();
    return () => {
      unmounting.current = true;
      element?.close();
    };
  }, []);

  function select(at: number): void {
    setCursor((now) =>
      now.results === view.results && now.at === at ? now : { results: view.results, at },
    );
  }

  async function open(how: OpenHow, at: number): Promise<void> {
    const hit = hits[at];

    if (hit === undefined || results === null) {
      return;
    }

    const root = hitRoot(hit, results.root, rootLookup(client, props.envKey, props.conversationId));
    const message = await runOpen(how, hit, {
      root,
      openFile: props.onOpenFile,
      insert: (snippet) => {
        insertIntoComposer(props.conversationId, snippet);
        props.onClose();
      },
      openInEditor: (ref, rootId) =>
        openFileInEditor({
          envKey: props.envKey,
          root,
          ref,
          storage: deviceStorage(),
          read: (path) => session.api.readFile(props.conversationId, path, rootId ?? null),
          navigate: (url) => window.location.assign(url),
          copy: copyText,
        }),
    });

    setOpenNote(message);
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    const action = resultKey(event, event.nativeEvent.isComposing, IS_MAC);

    if (action.kind === "none") {
      return;
    }

    event.preventDefault();

    if (action.kind === "move") {
      select(moveTarget(action.key, active, hits.length));
    } else {
      void open(action.how, active);
    }
  }

  return (
    <dialog
      ref={dialog}
      className="palette project-search"
      aria-label="Search the project"
      onClose={(event) => {
        /* viewer swap closes this; not a dismiss */
        if (!unmounting.current && !event.currentTarget.open) {
          props.onClose();
        }
      }}
      onCancel={(event) => {
        event.preventDefault();
        props.onClose();
      }}
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          props.onClose();
        }
      }}
    >
      <ProjectSearchHead
        listId={listId}
        activeId={current ? optionId(active) : undefined}
        input={view.input}
        where={whereLabel(
          results,
          session.environment.label,
          searchScope(props.index, props.envKey, props.conversationId),
        )}
        onInput={(input) => {
          setOpenNote(null);
          setInput(input);
        }}
        onKeyDown={onKeyDown}
        onClose={props.onClose}
      />
      {results !== null && results.files.length > 0 && !refused && (
        <ProjectSearchList
          listId={listId}
          results={results}
          input={view.input}
          active={active}
          stale={stale}
          files={files}
          onLink={(ref) => openLinked(ref, props.onOpenFile)}
          optionId={optionId}
          onActive={select}
          onPick={(at, event) => void open(hasCommand(event, IS_MAC) ? "editor" : "viewer", at)}
          onInsert={(at) => void open("insert", at)}
        />
      )}
      <footer className="palette-foot">
        <p className="palette-note" aria-live="polite" data-error={note?.error === true}>
          {note?.text}
          {note?.retry === true && (
            <button type="button" className="link-button" onClick={retry}>
              Try again
            </button>
          )}
        </p>
        {!isTouchOnly() && (
          <p className="palette-keys" aria-hidden="true">
            <span className="palette-hint">
              <kbd className="kbd">↵</kbd> open
            </span>
            <span className="palette-hint">
              <kbd className="kbd">{IS_MAC ? "⌘↵" : "Ctrl ↵"}</kbd> editor
            </span>
            <span className="palette-hint">
              <kbd className="kbd">⇧↵</kbd> insert
            </span>
          </p>
        )}
      </footer>
    </dialog>
  );
}
