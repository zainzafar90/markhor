import { lazy, Suspense, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { Tile } from "./attachment-tile.ts";
import { AttachmentTileView } from "./tile/attachment-tile-view.tsx";
import { tileOpening, type TileOpening } from "./tile/tile-open.ts";
import "../styles/attachments.css";

const ImageViewerDialog = lazy(() =>
  import("./image-viewer-dialog.tsx").then((module) => ({ default: module.ImageViewerDialog })),
);

/* staged files above the text; per device */
export function AttachmentStrip(props: {
  conversationId: string;
  tiles: readonly Tile[];
  /* set when images will not go as images */
  imageNote?: string | null;
}): ReactElement | null {
  const { staging } = useAppSession();
  const [open, setOpen] = useState<TileOpening | null>(null);

  if (props.tiles.length === 0) {
    return null;
  }

  return (
    <>
      <ul className="attachment-strip" aria-label="Attachments">
        {props.tiles.map((tile) => (
          <AttachmentTileView
            key={tile.id}
            tile={tile}
            note={props.imageNote ?? null}
            onOpen={() => setOpen(tileOpening(tile))}
            onRemove={() => staging.remove(props.conversationId, tile.id)}
          />
        ))}
      </ul>
      {open && (
        <Suspense fallback={null}>
          <ImageViewerDialog
            image={open.image}
            localUrl={open.localUrl}
            onClose={() => setOpen(null)}
          />
        </Suspense>
      )}
    </>
  );
}
