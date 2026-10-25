import type { ReactElement } from "react";

import { EMPTY_FRAME, StateArt } from "../art/state-art.tsx";
import type { TurnDiffReply } from "../contract/turn-diff-contract.ts";
import { DiffFiles } from "./diff-files.tsx";
import { diffNotices } from "./diff-summary.ts";
import {
  headMovedText,
  HONEST_LABEL,
  NOW_LABEL,
  STAND_IN_LABEL,
  changedText,
} from "./turn-diff-text.ts";

function Notes(props: { diff: TurnDiffReply }): ReactElement {
  const { diff } = props;
  const hidden = diff.total_files - diff.files.length;
  const notes = [
    ...(diff.stands_in ? [STAND_IN_LABEL] : []),
    ...(diff.head_moved === null ? [] : [headMovedText(diff.head_moved)]),
    ...(diff.truncated
      ? [`Showing the first ${diff.files.length}, and ${hidden} more files.`]
      : []),
    ...diffNotices({ files: diff.files, truncated: false }),
  ];

  return (
    <>
      <p className="turn-label" role="note">
        {diff.until.kind === "now" ? NOW_LABEL : HONEST_LABEL}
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

export function TurnDiffBody(props: { diff: TurnDiffReply }): ReactElement {
  const { diff } = props;

  return (
    <>
      <p className="diff-summary">
        <span className="panel-mono">
          {changedText({ files: diff.total_files, added: diff.additions, deleted: diff.deletions })}
        </span>
      </p>
      <Notes diff={diff} />
      <Untracked diff={diff} />
      {diff.files.length === 0 ? (
        <StateArt art={EMPTY_FRAME} title="No changes" className="diff-empty">
          <p>Nothing in the folder changed in this span.</p>
        </StateArt>
      ) : (
        <DiffFiles key={`${diff.from_run_id}:${diff.until.kind}`} files={diff.files} />
      )}
    </>
  );
}
