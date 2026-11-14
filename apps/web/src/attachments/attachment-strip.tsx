import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { Tile } from "./attachment-tile.ts";
import { AttachmentTileView } from "./tile/attachment-tile-view.tsx";
import "../styles/attachments.css";

/* staged files above the text; per device */
export function AttachmentStrip(props: {
  conversationId: string;
  tiles: readonly Tile[];
  /* set when images will not go as images */
  imageNote?: string | null;
}): ReactElement | null {
  const { staging } = useAppSession();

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
          onRemove={() => staging.remove(props.conversationId, tile.id)}
        />
      ))}
    </ul>
  );
}
