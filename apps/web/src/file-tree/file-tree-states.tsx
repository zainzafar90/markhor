import type { ReactElement, ReactNode } from "react";

import type { FolderListing } from "../files/use-folder-files.ts";
import { treeNotes } from "./file-tree-name.ts";

function Failure(props: { message: string; stale: boolean; retry(): void }): ReactElement {
  return (
    <div className="file-tree-failure" role="alert">
      <p>
        {props.stale ? "Could not refresh the list: " : "The files did not load: "}
        {props.message}
      </p>
      <button type="button" className="button small" onClick={props.retry}>
        Try again
      </button>
    </div>
  );
}

function Footer(props: {
  listing: FolderListing;
  onSearchProject: (() => void) | null;
  note: string | null;
}): ReactElement {
  const { listing } = props;
  const count = listing.files?.length ?? 0;
  const truncated = listing.load.kind === "ready" && listing.load.truncated;
  const notes = treeNotes({
    truncated,
    count,
    source: listing.source,
    updatedAt: listing.updatedAt,
  });

  return (
    <footer className="file-tree-footer">
      {notes.cut && (
        <p className="file-tree-note">
          {notes.cut}{" "}
          {props.onSearchProject && (
            <button type="button" className="link-button" onClick={props.onSearchProject}>
              Search the project
            </button>
          )}
        </p>
      )}
      {notes.walk && <p className="panel-muted file-tree-note">{notes.walk}</p>}
      <p className="panel-muted file-tree-note">{notes.age}</p>
      {props.note && (
        <p className="panel-muted file-tree-note" role="status">
          {props.note}
        </p>
      )}
    </footer>
  );
}

/* every state of the list, with the tree inside when there is one */
export function FileTreeStates(props: {
  listing: FolderListing;
  hasRows: boolean;
  onSearchProject: (() => void) | null;
  note: string | null;
  children: ReactNode;
}): ReactElement {
  const { listing } = props;
  const failed = listing.load.kind === "failed" ? listing.load.message : null;

  if (listing.files === null) {
    return failed === null ? (
      <p className="panel-muted file-tree-empty">Loading files…</p>
    ) : (
      <Failure message={failed} stale={false} retry={listing.retry} />
    );
  }

  return (
    <>
      {failed !== null && <Failure message={failed} stale retry={listing.retry} />}
      {listing.files.length === 0 && (
        <p className="panel-muted file-tree-empty">No files listed.</p>
      )}
      {props.children}
      <Footer listing={listing} onSearchProject={props.onSearchProject} note={props.note} />
    </>
  );
}
