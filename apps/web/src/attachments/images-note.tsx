import { useId, type ReactElement } from "react";

import { isSendable, type Tile } from "./attachment-tile.ts";

/* B14: no agent lists image input yet, so unknown */
export function ImagesNote(props: {
  tiles: readonly Tile[];
  asFiles: boolean;
  onAsFiles(next: boolean): void;
}): ReactElement | null {
  const id = useId();

  if (!props.tiles.some((tile) => tile.kind === "image" && isSendable(tile))) {
    return null;
  }

  return (
    <p className="composer-images-note" data-testid="images-note">
      <span>Image support for this model is not known; images go as images.</span>
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={props.asFiles}
          onChange={(event) => props.onAsFiles(event.target.checked)}
        />
        Send as saved paths
      </label>
    </p>
  );
}
