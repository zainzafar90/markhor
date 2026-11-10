import type { ReactElement } from "react";

import type { ComposerText } from "../use-composer-text.ts";
import { fencedBlocks } from "./fenced-blocks.ts";

export function CodeBlockPreviews(props: { draft: ComposerText }): ReactElement | null {
  const blocks = fencedBlocks(props.draft.text);

  if (blocks.length === 0) {
    return null;
  }

  return (
    <div className="draft-code" aria-label="Code block preview">
      {blocks.map((block) => (
        <figure key={block.start} className="md-code draft-code-block">
          <figcaption className="md-code-head">
            <span className="md-code-language">{block.language || "text"}</span>
          </figcaption>
          <pre className="draft-code-lines">
            <code>{block.code}</code>
          </pre>
        </figure>
      ))}
    </div>
  );
}
