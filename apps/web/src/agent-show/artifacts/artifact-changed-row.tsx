import type { ReactElement } from "react";

import { ArrowIcon } from "../../art/arrow-icons.tsx";
import { FileIcon } from "../../art/icon.tsx";
import type { ChangedArtifact } from "./artifacts-changed-list.ts";
import { changedRowLabel } from "./artifacts-text.ts";

function ChangeCounts(props: { entry: ChangedArtifact }): ReactElement | null {
  const { entry } = props;

  if (entry.created) {
    return <span className="artifact-size">new</span>;
  }

  if (entry.additions === null) {
    return null;
  }

  return (
    <span className="diff-counts tabular">
      <span className="diff-add">+{entry.additions}</span>
      <span className="diff-del">−{entry.deletions ?? 0}</span>
    </span>
  );
}

export function ArtifactChangedRow(props: {
  entry: ChangedArtifact;
  onOpen(entry: ChangedArtifact): void;
  onJump(entry: ChangedArtifact): void;
}): ReactElement {
  const { entry } = props;

  return (
    <li className="artifact-row">
      <button
        type="button"
        className="artifact-open"
        title={entry.path}
        aria-label={changedRowLabel(entry)}
        onClick={() => props.onOpen(entry)}
      >
        <span className="artifact-thumb" aria-hidden="true">
          <FileIcon size={16} />
        </span>
        <span className="artifact-text">
          <span className="artifact-name">{entry.name}</span>
          {entry.folder !== "" && <span className="artifact-detail">{entry.folder}</span>}
        </span>
        <ChangeCounts entry={entry} />
      </button>
      {entry.blockId === null ? (
        <span className="artifact-jump" aria-hidden="true" />
      ) : (
        <button
          type="button"
          className="icon-button artifact-jump"
          aria-label={`Jump to message that changed ${entry.name}`}
          title={entry.from === null ? "Jump to message" : `Jump to message: ${entry.from}`}
          onClick={() => props.onJump(entry)}
        >
          <ArrowIcon to="up" size={14} />
        </button>
      )}
    </li>
  );
}
