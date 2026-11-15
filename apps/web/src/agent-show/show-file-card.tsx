import { use, type ReactElement } from "react";

import type { Block } from "../contract/run/block-contract.ts";
import { isPageFile } from "../agent-pages/page-rule.ts";
import { usePagePlayer } from "../agent-pages/page-player-context.ts";
import { FileLinksContext } from "../file-links/file-links-context.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { LiveToolBlock } from "../transcript/tool/tool-block-live.tsx";
import { ShowFileImage } from "./show-file-image.tsx";
import { ShowFileLine } from "./show-file-line.tsx";
import { ShowPageCard } from "./page/show-page-card.tsx";
import { readShowFile, type ShownFile } from "./show-tool-output.ts";
import "./agent-show.css";

type ToolBlockData = Extract<Block, { kind: "tool" }>;

function ShowOtherFile(props: { file: ShownFile }): ReactElement {
  const links = use(FileLinksContext);
  const { path } = props.file;
  const open =
    links === null
      ? null
      : () => links.openViewer({ path, line: null, endLine: null, column: null });

  return <ShowFileLine file={props.file} gone={false} onOpen={open} />;
}

/* unreadable result stays a tool row */
export function ShowFileCard(props: {
  store: TranscriptStore;
  block: ToolBlockData;
}): ReactElement {
  const shown = readShowFile(props.block);
  const player = usePagePlayer();

  if (shown === null) {
    return <LiveToolBlock store={props.store} block={props.block} />;
  }

  return (
    <div className="show-group">
      <div className="show-items" role="group" aria-label="Shown files">
        {shown.files.map((file) => {
          if (file.kind === "image") {
            return <ShowFileImage key={file.path} file={file} />;
          }

          if (player !== null && isPageFile(file)) {
            return <ShowPageCard key={file.path} file={file} player={player} />;
          }

          return <ShowOtherFile key={file.path} file={file} />;
        })}
      </div>
      {shown.caption !== null && <p className="show-file-caption">{shown.caption}</p>}
    </div>
  );
}
