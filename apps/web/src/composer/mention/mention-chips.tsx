import type { KeyboardEvent, ReactElement } from "react";

import { CloseIcon, FileIcon, FolderIcon } from "../../art/icon.tsx";
import { fileName } from "../../files/file-items.ts";
import type { ComposerText } from "../use-composer-text.ts";
import { mentionTokens, withoutMention, type MentionToken } from "./mention-tokens.ts";

export function mentionLabel(token: MentionToken): string {
  const bare = token.folder ? token.path.slice(0, -1) : token.path;

  return token.folder ? `${fileName(bare)}/` : fileName(bare);
}

export function removeKey(event: KeyboardEvent, remove: () => void): void {
  if (event.key === "Backspace" || event.key === "Delete") {
    event.preventDefault();
    remove();
  }
}

export function MentionChips(props: { draft: ComposerText }): ReactElement | null {
  const { draft } = props;
  const tokens = mentionTokens(draft.text);

  if (tokens.length === 0) {
    return null;
  }

  function remove(token: MentionToken): void {
    draft.set(withoutMention(draft.text, token), token.start);
    draft.input.current?.focus();
  }

  return (
    <ul className="mention-chips" aria-label="Mentioned files and folders">
      {tokens.map((token) => (
        <li key={`${token.start}:${token.path}`} className="mention-chip" title={token.path}>
          <span aria-hidden="true">
            {token.folder ? <FolderIcon size={12} /> : <FileIcon size={12} />}
          </span>
          <span className="mention-chip-name">{mentionLabel(token)}</span>
          <button
            type="button"
            className="mention-chip-remove"
            aria-label={`Remove ${token.path}`}
            onClick={() => remove(token)}
            onKeyDown={(event) => removeKey(event, () => remove(token))}
          >
            <CloseIcon size={10} />
          </button>
        </li>
      ))}
    </ul>
  );
}
