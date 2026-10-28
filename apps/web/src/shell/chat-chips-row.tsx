import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { FileIcon } from "../art/icon.tsx";
import { diffTotals } from "../git/diff-summary.ts";
import { diffQuery } from "../git/use-diff.ts";
import { previewServersQuery } from "../preview/preview-queries.ts";
import "../styles/desktop-chat-chips.css";

/* desktop: files changed and the dev server, only when they exist */
export function ChatChipsRow(props: {
  conversationId: string;
  projectId: string | null;
  onOpenDiff(): void;
  onOpenPreview(): void;
}): ReactElement | null {
  const session = useAppSession();
  const enabled = props.projectId !== null;
  const diff = useQuery({ ...diffQuery(session, props.conversationId), enabled });
  const servers = useQuery({ ...previewServersQuery(session, props.conversationId), enabled });
  const files = diff.data?.kind === "ok" ? diff.data.diff.files : [];
  const totals = diffTotals(files);
  const server = servers.data?.servers[0];

  if (files.length === 0 && server === undefined) {
    return null;
  }

  return (
    <div className="chat-chips" aria-label="Changes and dev server">
      {files.length > 0 && (
        <button type="button" className="chat-chip tabular" onClick={props.onOpenDiff}>
          <span className="chat-chip-icon">
            <FileIcon size={12} />
          </span>
          <span>
            {totals.files} {totals.files === 1 ? "file" : "files"}
          </span>
          <span className="chat-chip-add">+{totals.additions}</span>
          <span className="chat-chip-del">−{totals.deletions}</span>
        </button>
      )}
      {server !== undefined && (
        <button type="button" className="chat-chip" onClick={props.onOpenPreview}>
          <span className="chat-chip-dot" aria-hidden="true" />
          <span className="chat-chip-mono">localhost:{server.port}</span>
        </button>
      )}
    </div>
  );
}
