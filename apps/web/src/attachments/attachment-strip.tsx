import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useLightbox } from "../lightbox/chat/lightbox-context.ts";
import { attachmentItem, urlItem, type LightboxItem } from "../lightbox/items/lightbox-item.ts";
import type { Tile } from "./attachment-tile.ts";
import { AttachmentTileView } from "./tile/attachment-tile-view.tsx";
import { tileOpening, type TileOpening } from "./tile/tile-open.ts";
import "../styles/attachments.css";

function stripItem(opening: TileOpening): LightboxItem {
  return opening.localUrl === null
    ? attachmentItem(opening.image, null)
    : urlItem(opening.localUrl, opening.image.name);
}

/* staged files above the text; per device */
export function AttachmentStrip(props: {
  conversationId: string;
  tiles: readonly Tile[];
  /* set when images will not go as images */
  imageNote?: string | null;
}): ReactElement | null {
  const { staging } = useAppSession();
  const lightbox = useLightbox();

  if (props.tiles.length === 0) {
    return null;
  }

  return (
    <ul className="attachment-strip" aria-label="Attachments">
      {props.tiles.map((tile) => (
        <AttachmentTileView
          key={tile.id}
          tile={tile}
          note={props.imageNote ?? null}
          onOpen={() => {
            const opening = tileOpening(tile);

            if (opening !== null) {
              lightbox.open(stripItem(opening));
            }
          }}
          onRemove={() => staging.remove(props.conversationId, tile.id)}
        />
      ))}
    </ul>
  );
}
