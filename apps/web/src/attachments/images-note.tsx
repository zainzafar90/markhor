import type { ReactElement } from "react";

import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import { isSendable, type Tile } from "./attachment-tile.ts";

/* B14: no agent lists image input yet, so unknown */
export function ImagesNote(props: {
  tiles: readonly Tile[];
  asFiles: boolean;
  onAsFiles(next: boolean): void;
}): ReactElement | null {
  if (!props.tiles.some((tile) => tile.kind === "image" && isSendable(tile))) {
    return null;
  }

  return (
    <p className="composer-images-note" data-testid="images-note">
      <span>Image support for this model is not known; images go as images.</span>
      <label>
        Send as saved paths
        <SettingsSwitch
          label="Send as saved paths"
          checked={props.asFiles}
          onChange={props.onAsFiles}
        />
      </label>
    </p>
  );
}
