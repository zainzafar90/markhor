import type { ReactElement } from "react";

import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { imageInput } from "../models/model-choices.ts";
import { useModelList } from "../models/use-model-list.ts";
import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import { imagesNoteText } from "./note/images-note-text.ts";
import { isSendable, type Tile } from "./attachment-tile.ts";

/* lists models only once an image shows */
export function ImagesNote(props: {
  tiles: readonly Tile[];
  harness: Harness | null;
  summary: Pick<ConversationSummary, "acp_agent"> | null;
  model: string;
  asFiles: boolean;
  onAsFiles(next: boolean): void;
}): ReactElement | null {
  if (!props.tiles.some((tile) => tile.kind === "image" && isSendable(tile))) {
    return null;
  }

  return <Listed {...props} />;
}

function Listed(props: Parameters<typeof ImagesNote>[0]): ReactElement {
  const { list } = useModelList(
    props.harness ?? "claude",
    props.harness !== null,
    props.summary?.acp_agent ?? null,
  );

  return (
    <p className="composer-images-note" data-testid="images-note">
      <span>{imagesNoteText(imageInput(list, props.model))}</span>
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
