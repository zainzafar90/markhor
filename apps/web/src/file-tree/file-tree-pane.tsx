import { useDeferredValue, useMemo, useRef, useState, type ReactElement } from "react";

import { BackIcon } from "../art/icon.tsx";
import { useAppSession } from "../app/app-context.tsx";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { askToLeave } from "../file-editor/file-editor-leave.ts";
import type { ReferenceDir } from "../contract/workspace/project-contract.ts";
import { FileViewerContent } from "../files/file-viewer-content.tsx";
import { useFilePrefetch } from "../files/use-file-prefetch.ts";
import { useFolderListing } from "../files/use-folder-files.ts";
import "../styles/file-tree.css";
import { PanelTabStrip } from "../shell/panel-tabs.tsx";
import "../styles/file-tree-view.css";
import "../styles/file-viewer.css";
import type { TreeNode } from "./file-tree-build.ts";
import { FileTreeContextMenu, type MenuTarget } from "./file-tree-context-menu.tsx";
import { FileTreeList } from "./file-tree-list.tsx";
import { treeRoots } from "./file-tree-roots.ts";
import { FileTreeStates } from "./file-tree-states.tsx";
import { FileTreeToolbar } from "./file-tree-toolbar.tsx";
import { useChangedFiles } from "./use-file-tree-changed.ts";
import { useFileTreeState } from "./use-file-tree-state.ts";

const NO_DOTS: ReadonlySet<string> = new Set();

const PHONE_ROW = 44;

const DESKTOP_ROW = 28;

function rowHeight(): number {
  return window.matchMedia("(pointer: coarse), (max-width: 640px)").matches
    ? PHONE_ROW
    : DESKTOP_ROW;
}

function leaveThen(next: () => void): void {
  void askToLeave().then((leave) => {
    if (leave) {
      next();
    }
  });
}

export function FileTreePane(props: {
  conversationId: string;
  references: readonly ReferenceDir[];
  /* null when no project search can open */
  onSearchProject: (() => void) | null;
}): ReactElement {
  const { conversationId } = props;
  const envKey = useAppSession().environment.key;
  const roots = useMemo(() => treeRoots(props.references), [props.references]);
  const [chosen, setChosen] = useState<RootId>(null);
  const rootId = roots.some((root) => root.id === chosen) ? chosen : null;
  const [query, setQuery] = useState("");
  const [openPath, setOpenPath] = useState<string | null>(null);
  const [dirty, setDirty] = useState(false);
  const [menu, setMenu] = useState<MenuTarget | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const anchor = useRef<HTMLElement | null>(null);
  const listing = useFolderListing(conversationId, true, rootId);
  const prefetch = useFilePrefetch(conversationId);
  const applied = useDeferredValue(query);
  const state = useFileTreeState(
    `${envKey}:${conversationId}:${rootId ?? ""}`,
    listing.files,
    applied,
  );
  const changed = useChangedFiles(conversationId, openPath, rootId === null);

  function open(path: string): void {
    void askToLeave().then((leave) => {
      if (leave) {
        setOpenPath(path);
        changed.markSeen(path);
      }
    });
  }

  function chooseRoot(id: RootId): void {
    void askToLeave().then((leave) => {
      if (leave) {
        setChosen(id);
        setQuery("");
        setOpenPath(null);
      }
    });
  }

  function openBest(): void {
    const best = state.filter?.paths[0];

    if (best !== undefined) {
      open(best);
      setQuery("");
      state.reveal(best);
    }
  }

  function openMenu(node: TreeNode, element: HTMLElement): void {
    anchor.current = element;
    setNote(null);
    setMenu({ node, anchor });
  }

  return (
    <aside className="diff-pane file-tree-pane" aria-label="Files" data-viewing={openPath !== null}>
      <header className="session-panel-head">
        <PanelTabStrip />
        <button
          type="button"
          className="button small"
          aria-busy={listing.refreshing}
          disabled={listing.refreshing}
          onClick={listing.retry}
        >
          Refresh
        </button>
      </header>
      <div className="file-tree-body">
        <section className="file-tree-side" aria-label="File tree">
          <FileTreeToolbar
            roots={roots}
            rootId={rootId}
            query={query}
            filter={state.filter}
            onRoot={chooseRoot}
            onQuery={setQuery}
            onEnter={openBest}
          />
          <FileTreeStates
            listing={listing}
            hasRows={state.rows.length > 0}
            onSearchProject={props.onSearchProject}
            note={note}
          >
            <FileTreeList
              rows={state.rows}
              open={state.open}
              selected={openPath}
              dots={rootId === null ? changed.dots : NO_DOTS}
              resetKey={`${rootId ?? ""}:${applied}`}
              query={applied}
              rowHeight={rowHeight()}
              onToggle={state.toggle}
              prefetch={(path) => prefetch(path, rootId)}
              onOpen={open}
              onMenu={openMenu}
            />
          </FileTreeStates>
        </section>
        <section className="file-tree-view" aria-label="File">
          {openPath === null ? (
            <p className="panel-muted file-tree-empty">Pick a file to read it here.</p>
          ) : (
            <>
              <div className="file-tree-view-head">
                <button
                  type="button"
                  className="button small quiet file-tree-back"
                  onClick={() => leaveThen(() => setOpenPath(null))}
                >
                  <BackIcon size={12} /> Files
                </button>
                <span className="file-tree-view-path">
                  {openPath}
                  {dirty && <span className="fe-dot" role="img" aria-label="Unsaved changes" />}
                </span>
              </div>
              <FileViewerContent
                key={`${rootId ?? ""}:${openPath}`}
                envKey={envKey}
                conversationId={conversationId}
                path={openPath}
                rootId={rootId}
                onDirtyChange={setDirty}
              />
            </>
          )}
        </section>
      </div>
      {menu && (
        <FileTreeContextMenu
          target={menu}
          envKey={envKey}
          conversationId={conversationId}
          rootId={rootId}
          root={listing.root}
          onNote={setNote}
          onClose={() => setMenu(null)}
        />
      )}
    </aside>
  );
}
