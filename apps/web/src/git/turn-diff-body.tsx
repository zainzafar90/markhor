import type { ReactElement } from "react";

import { EMPTY_FRAME, StateArt } from "../art/state-art.tsx";
import type { TurnDiffReply } from "../contract/turn-diff-contract.ts";
import { TurnDiffFiles } from "./turn-diff-files.tsx";
import { headMovedText, STAND_IN_LABEL, changedText } from "./turn-diff-text.ts";
import { tooLargeNotice } from "./turn-patch-want.ts";

function Notes(props: { diff: TurnDiffReply; label: string }): ReactElement {
  const { diff } = props;
  const hidden = diff.total_files - diff.files.length;
  const notes = [
    ...(diff.stands_in ? [STAND_IN_LABEL] : []),
    ...(diff.head_moved === null ? [] : [headMovedText(diff.head_moved)]),
    ...(diff.truncated
      ? [`Showing the first ${diff.files.length}, and ${hidden} more files.`]
      : []),
    ...[tooLargeNotice(diff.files)].filter((note) => note !== null),
  ];

  return (
    <>
      <p className="turn-label" role="note">
        {props.label}
      </p>
      {notes.map((note) => (
        <p key={note} className="diff-notice" role="note">
          {note}
        </p>
      ))}
    </>
  );
}

/* paths checkpoints left out are never shown as unchanged */
function Untracked(props: { diff: TurnDiffReply }): ReactElement | null {
  const { skipped, skipped_total: total } = props.diff;

  if (total === 0) {
    return null;
  }

  return (
    <details className="turn-untracked">
      <summary>Not tracked by checkpoints ({total})</summary>
      <ul>
        {skipped.map((path) => (
          <li key={path} className="panel-mono">
            {path}
          </li>
        ))}
      </ul>
      {total > skipped.length && <p>and {total - skipped.length} more.</p>}
    </details>
  );
}

export function TurnDiffBody(props: {
  conversationId: string;
  envLabel: string;
  diff: TurnDiffReply;
  label: string;
}): ReactElement {
  const { diff } = props;

  return (
    <>
      <p className="diff-summary">
        <span className="panel-mono">
          {changedText({ files: diff.total_files, added: diff.additions, deleted: diff.deletions })}
        </span>
      </p>
      <Notes diff={diff} label={props.label} />
      <Untracked diff={diff} />
      {diff.files.length === 0 ? (
        <StateArt art={EMPTY_FRAME} title="No changes" className="diff-empty">
          <p>Nothing in the folder changed in this span.</p>
        </StateArt>
      ) : (
        <TurnDiffFiles
          key={`${diff.from_run_id}:${diff.until.kind}`}
          conversationId={props.conversationId}
          envLabel={props.envLabel}
          diff={diff}
        />
      )}
    </>
  );
}
