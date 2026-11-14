import { use, type ReactElement } from "react";

import { formatBytes } from "../attachments/attachment-limits.ts";
import type { Block } from "../contract/run/block-contract.ts";
import { FileLinksContext } from "../file-links/file-links-context.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { LiveToolBlock } from "../transcript/tool/tool-block-live.tsx";
import { ShowFileImage } from "./show-file-image.tsx";
import { fileNameOf } from "./show-file-name.ts";
import { readShowFile, type ShownFile } from "./show-tool-output.ts";
import "../styles/agent-card.css";
import "./agent-show.css";

type ToolBlockData = Extract<Block, { kind: "tool" }>;

function ShowFileRow(props: { file: ShownFile }): ReactElement {
  const links = use(FileLinksContext);
  const { path, size } = props.file;
  const content = (
    <>
      <span className="show-file-name">{fileNameOf(path)}</span>
      <span className="show-file-size">{formatBytes(size)}</span>
    </>
  );

  if (links === null) {
    return <div className="show-file-row">{content}</div>;
  }

  return (
    <button
      type="button"
      className="show-file-row show-file-open"
      title={path}
      aria-label={`Open ${fileNameOf(path)}`}
      onClick={() => links.openViewer({ path, line: null, endLine: null, column: null })}
    >
      {content}
    </button>
  );
}

/* unreadable result stays a tool row */
export function ShowFileCard(props: {
  store: TranscriptStore;
  block: ToolBlockData;
}): ReactElement {
  const shown = readShowFile(props.block);

  if (shown === null) {
    return <LiveToolBlock store={props.store} block={props.block} />;
  }

  return (
    <div className="agent-card-block show-file-block">
      <section className="agent-card show-file-card" aria-label="Shown files">
        {shown.files.map((file) =>
          file.kind === "image" ? (
            <ShowFileImage key={file.path} file={file} />
          ) : (
            <ShowFileRow key={file.path} file={file} />
          ),
        )}
      </section>
      {shown.caption !== null && <p className="show-file-caption">{shown.caption}</p>}
    </div>
  );
}
