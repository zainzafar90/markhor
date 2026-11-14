import type { ReactElement, ReactNode } from "react";

import { formatBytes } from "../attachments/attachment-limits.ts";
import { fileNameOf } from "./show-file-name.ts";
import type { ShownFile } from "./show-tool-output.ts";
import "./agent-show.css";

function FileIcon(): ReactElement {
  return (
    <svg className="show-file-icon" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path
        d="M4 1.75h5l3.25 3.25v9.25H4z M9 1.75V5h3.25"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.2"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/* gone files say so, not the size */
export function ShowFileLine(props: {
  file: ShownFile;
  gone: boolean;
  onOpen: (() => void) | null;
}): ReactElement {
  const { path, size } = props.file;
  const name = fileNameOf(path);
  const content: ReactNode = (
    <>
      <FileIcon />
      <span className="show-file-name">{name}</span>
      <span className="show-file-size">{props.gone ? "not available" : formatBytes(size)}</span>
    </>
  );

  if (props.onOpen === null || props.gone) {
    return (
      <div className="show-file-line" title={path}>
        {content}
      </div>
    );
  }

  return (
    <button
      type="button"
      className="show-file-line show-file-open"
      title={path}
      aria-label={`Open ${name}`}
      onClick={props.onOpen}
    >
      {content}
    </button>
  );
}
