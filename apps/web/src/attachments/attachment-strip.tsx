import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { CloseIcon, FileIcon } from "../art/icon.tsx";
import { formatBytes } from "./attachment-limits.ts";
import { tileStateText, type Tile } from "./attachment-tile.ts";
import { useAttachmentThumbnail } from "./use-attachment-thumbnail.ts";
import "../styles/attachments.css";

function TileImage(props: { tile: Tile }): ReactElement {
  const { tile } = props;
  const server = useAttachmentThumbnail(tile.id, tile.preview === null && tile.serverThumbnail);
  const url = tile.preview ?? (server.kind === "ready" ? server.url : null);

  if (url === null) {
    return <FileIcon size={18} />;
  }

  return <img className="attachment-tile-image" src={url} alt="" draggable={false} />;
}

function TileView(props: { tile: Tile; onRemove(): void }): ReactElement {
  const { tile } = props;
  const status = tileStateText(tile.state);
  const bad = ["refused", "failed", "lost"].includes(tile.state.kind);
  const sent = tile.state.kind === "uploading" ? tile.state.sent : null;

  return (
    <li
      className={bad ? "attachment-tile attachment-tile-bad" : "attachment-tile"}
      data-testid="attachment-tile"
      data-state={tile.state.kind}
      data-kind={tile.kind}
      aria-label={`${tile.name}, ${formatBytes(tile.size)}${status ? `. ${status}` : ""}`}
    >
      <span className="attachment-tile-thumb">
        {tile.kind === "image" ? <TileImage tile={tile} /> : <FileIcon size={18} />}
      </span>
      <span className="attachment-tile-text">
        <span className="attachment-tile-name">{tile.name}</span>
        <span className="attachment-tile-meta" role={bad ? "alert" : undefined}>
          {status ?? formatBytes(tile.size)}
        </span>
      </span>
      {sent !== null && (
        <progress
          className="attachment-tile-progress"
          value={sent}
          max={Math.max(tile.size, 1)}
          aria-label={`Uploading ${tile.name}`}
        />
      )}
      <button
        type="button"
        className="attachment-tile-remove"
        aria-label={`Remove ${tile.name}`}
        onClick={props.onRemove}
      >
        <CloseIcon size={12} />
      </button>
    </li>
  );
}

/* staged files above the text; per device */
export function AttachmentStrip(props: {
  conversationId: string;
  tiles: readonly Tile[];
}): ReactElement | null {
  const { staging } = useAppSession();

  if (props.tiles.length === 0) {
    return null;
  }

  return (
    <ul className="attachment-strip" aria-label="Attachments">
      {props.tiles.map((tile) => (
        <TileView
          key={tile.id}
          tile={tile}
          onRemove={() => staging.remove(props.conversationId, tile.id)}
        />
      ))}
    </ul>
  );
}
