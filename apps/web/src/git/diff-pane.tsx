import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { CloseIcon } from "../art/icon.tsx";
import { EMPTY_FRAME, StateArt } from "../art/state-art.tsx";
import type { DiffReply } from "../contract/git-contract.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { DiffCounts } from "./changes-card.tsx";
import { DiffFileView } from "./diff-file-view.tsx";
import { diffNotices, openAtFirst } from "./diff-summary.ts";
import { diffQuery } from "./use-diff.ts";

function DiffBody(props: { diff: DiffReply }): ReactElement {
  const { diff } = props;
  const [open, setOpen] = useState(() => openAtFirst(diff.files));
  const notices = diffNotices(diff);

  if (diff.files.length === 0) {
    return (
      <StateArt art={EMPTY_FRAME} title="No changes" className="diff-empty">
        <p>Nothing differs from {diff.base_branch} yet.</p>
      </StateArt>
    );
  }

  function toggle(path: string, next: boolean): void {
    setOpen((current) => {
      const copy = new Set(current);

      if (next) {
        copy.add(path);
      } else {
        copy.delete(path);
      }

      return copy;
    });
  }

  return (
    <>
      <p className="diff-summary">
        <span className="panel-mono">
          {diff.branch ?? "detached HEAD"} → {diff.base_branch}
        </span>
        <DiffCounts diff={diff} />
      </p>
      {notices.map((notice) => (
        <p key={notice} className="diff-notice" role="note">
          {notice}
        </p>
      ))}
      <nav className="diff-files" aria-label="Changed files">
        {diff.files.map((file) => (
          <a
            key={file.path}
            href={`#diff-${file.path}`}
            className="diff-files-link"
            onClick={() => toggle(file.path, true)}
          >
            {file.path}
          </a>
        ))}
      </nav>
      {diff.files.map((file) => (
        <DiffFileView
          key={file.path}
          file={file}
          open={open.has(file.path)}
          onToggle={(next) => toggle(file.path, next)}
        />
      ))}
    </>
  );
}

export function DiffPane(props: {
  conversationId: string;
  envLabel: string;
  onBack(): void;
  onClose(): void;
}): ReactElement {
  const session = useAppSession();
  const query = useQuery(diffQuery(session, props.conversationId));
  const load = query.data;

  return (
    <aside className="diff-pane" aria-label="Diff">
      <header className="session-panel-head">
        <button type="button" className="button small quiet" onClick={props.onBack}>
          ← Session
        </button>
        <h2 className="label">Diff</h2>
        <button
          type="button"
          className="icon-button"
          aria-label="Refresh diff"
          title="Refresh"
          onClick={() => void query.refetch()}
        >
          ↻
        </button>
        <button
          type="button"
          className="icon-button"
          aria-label="Close diff"
          onClick={props.onClose}
        >
          <CloseIcon size={16} />
        </button>
      </header>
      <div className="diff-pane-body">
        {query.isPending && <p className="panel-muted">Reading git…</p>}
        {load?.kind === "failed" && (
          <p className="panel-muted" role="alert">
            {workspaceErrorCopy(load.result, { envLabel: props.envLabel })}
          </p>
        )}
        {load?.kind === "ok" && <DiffBody key={load.diff.base_commit} diff={load.diff} />}
      </div>
    </aside>
  );
}
