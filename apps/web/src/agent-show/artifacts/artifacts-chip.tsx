import { use, useEffect, useRef, useState, type ReactElement } from "react";

import { StackIcon } from "../../art/icon.tsx";
import { FileLinksContext } from "../../file-links/file-links-context.ts";
import { useLightbox } from "../../lightbox/chat/lightbox-context.ts";
import { pathItem } from "../../lightbox/items/lightbox-item.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { usePanelWidth } from "../../shell/use-shell-width.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import type { Artifact } from "./artifacts-list.ts";
import { ArtifactsListView } from "./artifacts-list-view.tsx";
import { ArtifactsPopover } from "./artifacts-popover.tsx";
import { artifactsLabel } from "./artifacts-text.ts";
import { useArtifacts } from "./use-artifacts.ts";
import "./artifacts.css";

/* hidden at zero; the list opens above it */
export function ArtifactsChip(props: { store: TranscriptStore }): ReactElement | null {
  const { store } = props;
  const entries = useArtifacts(store);
  const button = useRef<HTMLButtonElement>(null);
  const refocus = useRef(false);
  const [open, setOpen] = useState(false);
  const phone = usePanelWidth() === "phone";
  const lightbox = useLightbox();
  const links = use(FileLinksContext);

  /* modal sheet keeps page inert until unmounted */
  useEffect(() => {
    if (!open && refocus.current) {
      refocus.current = false;
      button.current?.focus();
    }
  }, [open]);

  if (entries.length === 0) {
    return null;
  }

  function close(returnFocus: boolean): void {
    refocus.current = returnFocus;
    setOpen(false);
  }

  function openEntry(entry: Artifact): void {
    close(false);

    if (entry.kind === "image") {
      lightbox.open(pathItem(entry.path));
    } else {
      links?.openViewer({ path: entry.path, line: null, endLine: null, column: null });
    }
  }

  function jumpTo(entry: Artifact): void {
    close(false);
    void store.jumpTo({ blockId: entry.blockId, ordinal: entry.ordinal });
  }

  const list = <ArtifactsListView entries={entries} onOpen={openEntry} onJump={jumpTo} />;

  return (
    <div className="artifacts-line">
      <button
        ref={button}
        type="button"
        className="artifacts-chip tabular"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-label={artifactsLabel(entries.length)}
        /* press must not blur open popover */
        onMouseDown={(event) => open && event.preventDefault()}
        onClick={() => (open ? close(true) : setOpen(true))}
      >
        <StackIcon size={13} />
        <span>Artifacts · {entries.length}</span>
      </button>
      {open && phone && (
        <ModalDialog title="Artifacts" onClose={() => close(true)}>
          {list}
        </ModalDialog>
      )}
      {open && !phone && (
        <ArtifactsPopover anchor={button} onClose={close}>
          {list}
        </ArtifactsPopover>
      )}
    </div>
  );
}
