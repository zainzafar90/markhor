import { use, useEffect, useRef, useState, type ReactElement } from "react";

import { isPageFile } from "../../agent-pages/page-rule.ts";
import { usePagePlayer } from "../../agent-pages/page-player-context.ts";
import { StackIcon } from "../../art/icon.tsx";
import { FileLinksContext } from "../../file-links/file-links-context.ts";
import { DiffFileOpenContext } from "../../git/turn-diff-link.tsx";
import { useLightbox } from "../../lightbox/chat/lightbox-context.ts";
import { pathItem } from "../../lightbox/items/lightbox-item.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { usePanelWidth } from "../../shell/use-shell-width.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import type { ChangedArtifact, ShownArtifact } from "./artifacts-changed-list.ts";
import { canvasItemsOf, hasCanvas } from "../../agent-canvas/layout/canvas-items.ts";
import { useCanvasOpener } from "../../agent-canvas/pane/canvas-opener-context.ts";
import { CanvasArtifactsHead } from "../../agent-canvas/pane/canvas-artifacts-head.tsx";
import { ArtifactsListView } from "./artifacts-list-view.tsx";
import { ArtifactsPopover } from "./artifacts-popover.tsx";
import { artifactsLabel } from "./artifacts-text.ts";
import { useArtifacts } from "./use-artifacts.ts";
import "./artifacts.css";

/* hidden at zero; the list opens above it */
export function ArtifactsChip(props: {
  store: TranscriptStore;
  conversationId: string;
  projectId: string | null;
}): ReactElement | null {
  const { store, conversationId, projectId } = props;
  const list = useArtifacts(store, { conversationId, projectId });
  const button = useRef<HTMLButtonElement>(null);
  const refocus = useRef(false);
  const [open, setOpen] = useState(false);
  const phone = usePanelWidth() === "phone";
  const lightbox = useLightbox();
  const links = use(FileLinksContext);
  const player = usePagePlayer();
  const openDiff = use(DiffFileOpenContext);
  const openCanvas = useCanvasOpener();

  /* modal sheet keeps page inert until unmounted */
  useEffect(() => {
    if (!open && refocus.current) {
      refocus.current = false;
      button.current?.focus();
    }
  }, [open]);

  const shown = player?.shown;
  const entries = list.shown;

  /* newer card reloads the playing page */
  useEffect(() => {
    for (const entry of entries) {
      if (isPageFile(entry)) {
        shown?.(entry.path, entry.blockId);
      }
    }
  }, [entries, shown]);

  if (list.count === 0) {
    return null;
  }

  function close(returnFocus: boolean): void {
    refocus.current = returnFocus;
    setOpen(false);
  }

  function openEntry(entry: ShownArtifact): void {
    close(false);

    if (entry.kind === "image") {
      lightbox.open(pathItem(entry.path));
    } else if (player !== null && isPageFile(entry)) {
      const { path, name } = entry;

      player.play(
        { conversationId: player.conversationId, path, name, title: name },
        button.current,
      );
    } else {
      links?.openViewer({ path: entry.path, line: null, endLine: null, column: null });
    }
  }

  function openChanged(entry: ChangedArtifact): void {
    close(false);

    if (openDiff !== null) {
      openDiff(entry.path);
    } else {
      links?.openViewer({ path: entry.path, line: null, endLine: null, column: null });
    }
  }

  function jumpTo(target: { blockId: string | null; ordinal: number | null }): void {
    if (target.blockId === null || target.ordinal === null) {
      return;
    }

    close(false);
    void store.jumpTo({ blockId: target.blockId, ordinal: target.ordinal });
  }

  const view = (
    <>
      {openCanvas !== null && hasCanvas(canvasItemsOf(list.shown)) && (
        <CanvasArtifactsHead
          onOpen={() => {
            close(false);
            openCanvas();
          }}
        />
      )}
      <ArtifactsListView
        list={list}
        actions={{
          onOpen: openEntry,
          onJump: jumpTo,
          onOpenChanged: openChanged,
          onJumpChanged: jumpTo,
        }}
      />
    </>
  );

  return (
    <div className="artifacts-line">
      <button
        ref={button}
        type="button"
        className="artifacts-chip tabular"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-label={artifactsLabel(list.count)}
        /* press must not blur open popover */
        onMouseDown={(event) => open && event.preventDefault()}
        onClick={() => (open ? close(true) : setOpen(true))}
      >
        <StackIcon size={13} />
        <span>Artifacts · {list.count}</span>
      </button>
      {open && phone && (
        <ModalDialog title="Artifacts" onClose={() => close(true)}>
          {view}
        </ModalDialog>
      )}
      {open && !phone && (
        <ArtifactsPopover anchor={button} onClose={close}>
          {view}
        </ArtifactsPopover>
      )}
    </div>
  );
}
