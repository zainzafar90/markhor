import type { ReactElement } from "react";

import { BranchIcon, CloseIcon } from "../../art/icon.tsx";
import { removeKey } from "../mention/mention-chips.tsx";
import type { ComposerText } from "../use-composer-text.ts";
import { prTokens, withoutPr, type PrToken } from "./pr-tokens.ts";

export function PrChips(props: { draft: ComposerText }): ReactElement | null {
  const { draft } = props;
  const tokens = prTokens(draft.text);

  if (tokens.length === 0) {
    return null;
  }

  function remove(token: PrToken): void {
    draft.set(withoutPr(draft.text, token), token.start);
    draft.input.current?.focus();
  }

  return (
    <ul className="mention-chips" aria-label="Attached pull requests">
      {tokens.map((token) => (
        <li key={`${token.start}:${token.url}`} className="mention-chip" title={token.url}>
          <span aria-hidden="true">
            <BranchIcon size={12} />
          </span>
          <span className="mention-chip-name">{`#${token.number}`}</span>
          <button
            type="button"
            className="mention-chip-remove"
            aria-label={`Remove pull request ${token.number}`}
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
