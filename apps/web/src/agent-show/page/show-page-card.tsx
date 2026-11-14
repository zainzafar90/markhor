import { useRef, type ReactElement } from "react";

import { formatBytes } from "../../attachments/attachment-limits.ts";
import { useInView } from "../../git/use-in-view.ts";
import type { PagePlayer } from "../../agent-pages/page-player-context.ts";
import { usePageLink } from "../../agent-pages/link/use-page-link.ts";
import { PageStill } from "./show-page-still.tsx";
import { fileNameOf } from "../show-file-name.ts";
import type { ShownFile } from "../show-tool-output.ts";
import "./show-page.css";

function PlayIcon(): ReactElement {
  return (
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" className="page-play-icon">
      <path d="M5 3.2v9.6L12.8 8z" fill="currentColor" />
    </svg>
  );
}

/* fixed box; no request until near */
export function ShowPageCard(props: { file: ShownFile; player: PagePlayer }): ReactElement {
  const { file, player } = props;
  const box = useRef<HTMLDivElement>(null);
  const play = useRef<HTMLButtonElement>(null);
  const near = useInView(box);
  const { state } = usePageLink(player.conversationId, file.path, near, false);
  const name = fileNameOf(file.path);
  const failed = state.kind === "failed";
  const title = state.kind === "ready" && state.link.title !== "" ? state.link.title : name;

  function open(): void {
    player.play(
      { conversationId: player.conversationId, path: file.path, name, title },
      play.current,
    );
  }

  return (
    <figure className="page-card">
      <div className="page-card-box" ref={box}>
        {state.kind === "ready" && <PageStill src={state.link.stillUrl} />}
        {failed && <span className="show-tile-gone">not available</span>}
        <button
          ref={play}
          type="button"
          className="page-play"
          disabled={failed}
          aria-label={`Play ${title}`}
          onClick={open}
        >
          <PlayIcon />
          <span>Play</span>
        </button>
      </div>
      <figcaption className="page-card-meta" title={file.path}>
        <span className="page-card-title">{title}</span>
        <span className="show-file-size">
          {name} · {formatBytes(file.size)}
        </span>
      </figcaption>
    </figure>
  );
}
