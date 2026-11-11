import type { ReactElement } from "react";

import type { ComposerText } from "../use-composer-text.ts";
import { CodeBlockPreview } from "./code-block-preview.tsx";
import { fencedBlocks } from "./fenced-blocks.ts";

export function CodeBlockPreviews(props: { draft: ComposerText }): ReactElement | null {
  const blocks = fencedBlocks(props.draft.text);

  if (blocks.length === 0) {
    return null;
  }

  return (
    <div className="draft-code" aria-label="Code block preview">
      {blocks.map((block) => (
        <CodeBlockPreview key={block.start} block={block} />
      ))}
    </div>
  );
}
