import { useId, type ReactElement } from "react";

import { CloseIcon, FileIcon } from "../../art/icon.tsx";
import { tileStateText, type Tile } from "../attachment-tile.ts";
import { useAttachmentThumbnail } from "../use-attachment-thumbnail.ts";
import { tileOpening } from "./tile-open.ts";
import { extensionLabel, isBadTile, tileLabel } from "./tile-label.ts";

function ImageFace(props: { tile: Tile }): ReactElement | null {
  const { tile } = props;
  const server = useAttachmentThumbnail(tile.id, tile.preview === null && tile.serverThumbnail);
  const url = tile.preview ?? (server.kind === "ready" ? server.url : null);

  if (url !== null) {
    return <img className="attachment-tile-image" src={url} alt="" draggable={false} />;
  }

  /* only a missing thumbnail shows the icon */
  return server.kind === "loading" || tile.state.kind === "preparing" ? null : <FileFace />;
}

function FileFace(props: { name?: string }): ReactElement {
  return (
    <span className="attachment-tile-file">
      <FileIcon size={20} />
      {props.name !== undefined && <span>{extensionLabel(props.name)}</span>}
    </span>
  );
}

function UploadBar(props: { tile: Tile }): ReactElement | null {
  const { tile } = props;

  if (tile.state.kind !== "uploading") {
    return null;
  }

  return (
    <progress
      className="attachment-tile-progress"
      value={tile.state.sent}
      max={Math.max(tile.size, 1)}
      aria-label={`Uploading ${tile.name}`}
    />
  );
}

export function AttachmentTileView(props: {
  tile: Tile;
  note: string | null;
  onOpen(): void;
  onRemove(): void;
}): ReactElement {
  const { tile } = props;
  const noteId = useId();
  const bad = isBadTile(tile);
  const note = tile.kind === "image" ? props.note : null;
  const label = tileLabel(tile);
  const openable = tileOpening(tile) !== null;

  return (
    <li
      className={bad ? "attachment-tile attachment-tile-bad" : "attachment-tile"}
      data-testid="attachment-tile"
      data-state={tile.state.kind}
      data-kind={tile.kind}
      title={note === null ? label : `${label}. ${note}`}
      aria-label={label}
      aria-describedby={note === null ? undefined : noteId}
    >
      {tile.kind === "image" ? <ImageFace tile={tile} /> : <FileFace name={tile.name} />}
      {openable && (
        <button
          type="button"
          className="attachment-tile-open"
          aria-label={`Open ${tile.name}`}
          onClick={props.onOpen}
        />
      )}
      <UploadBar tile={tile} />
      {bad && (
        <span className="visually-hidden" role="alert">
          {tileStateText(tile.state)}
        </span>
      )}
      {note !== null && (
        <>
          <span className="attachment-tile-mark" aria-hidden="true">
            !
          </span>
          <span id={noteId} className="visually-hidden">
            {note}
          </span>
        </>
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
