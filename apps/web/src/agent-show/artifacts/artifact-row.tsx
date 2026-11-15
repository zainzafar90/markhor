import { useState, type ReactElement } from "react";

import { ArrowIcon } from "../../art/arrow-icons.tsx";
import { formatBytes } from "../../attachments/attachment-limits.ts";
import { isPageFile } from "../../agent-pages/page-rule.ts";
import { imageIsRow } from "../show-file-image-rule.ts";
import { ArtifactThumb } from "./artifact-thumb.tsx";
import type { ShownArtifact } from "./artifacts-changed-list.ts";
import { artifactRowLabel } from "./artifacts-text.ts";

function detailOf(entry: ShownArtifact): string {
  return entry.caption ?? (entry.folder === "" ? (entry.from ?? "") : entry.folder);
}

export function ArtifactRow(props: {
  entry: ShownArtifact;
  onOpen(entry: ShownArtifact): void;
  onJump(entry: ShownArtifact): void;
}): ReactElement {
  const { entry } = props;
  const image = entry.kind === "image";
  const [failed, setFailed] = useState(false);
  const gone = image && (failed || imageIsRow(entry));
  const detail = detailOf(entry);

  return (
    <li className="artifact-row">
      <button
        type="button"
        className="artifact-open"
        disabled={gone}
        title={entry.path}
        aria-label={artifactRowLabel(entry, gone)}
        onClick={() => props.onOpen(entry)}
      >
        <ArtifactThumb path={entry.path} image={image && !gone} onGone={() => setFailed(true)} />
        <span className="artifact-text">
          <span className="artifact-name">{entry.name}</span>
          {detail !== "" && <span className="artifact-detail">{detail}</span>}
        </span>
        {isPageFile(entry) && <span className="artifact-mark">Page</span>}
        {entry.edited && <span className="artifact-mark">edited</span>}
        <span className="artifact-size">{gone ? "not available" : formatBytes(entry.size)}</span>
      </button>
      <button
        type="button"
        className="icon-button artifact-jump"
        aria-label={`Jump to message with ${entry.name}`}
        title={entry.from === null ? "Jump to message" : `Jump to message: ${entry.from}`}
        onClick={() => props.onJump(entry)}
      >
        <ArrowIcon to="up" size={14} />
      </button>
    </li>
  );
}
