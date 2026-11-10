import type { ReactElement } from "react";

import { FileIcon, FolderIcon } from "../../art/icon.tsx";
import { mentionLabel } from "./mention-chips.tsx";
import { uniqueMentions } from "./mention-tokens.ts";
import { uniqueMentions } from "./mention-sent.ts";

export function SentMentionChips(props: { text: string }): ReactElement | null {
  const tokens = uniqueMentions(props.text);

  if (tokens.length === 0) {
    return null;
  }

  return (
    <ul className="mention-chips mention-chips-sent" aria-label="Files and folders mentioned">
      {tokens.map((token) => (
        <li key={token.path} className="mention-chip" title={token.path}>
          <span aria-hidden="true">
            {token.folder ? <FolderIcon size={12} /> : <FileIcon size={12} />}
          </span>
          <span className="mention-chip-name">{mentionLabel(token)}</span>
        </li>
      ))}
    </ul>
  );
}
