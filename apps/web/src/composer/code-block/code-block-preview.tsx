import type { ReactElement } from "react";

import { isPlainText } from "../../files/file-viewer-plain.ts";
import { useHighlightedLines } from "../../files/use-highlighted-lines.ts";
import { CodeLines } from "../../markdown/code/markdown-code-view.tsx";
import type { FencedBlock } from "./fenced-blocks.ts";

export function CodeBlockPreview(props: { block: FencedBlock }): ReactElement {
  const { block } = props;
  const language = block.language === "" ? null : block.language;
  const plain = isPlainText(block.code, language);
  const tones = useHighlightedLines("composer-draft", block.code, language, !plain);

  return (
    <figure className="md-code draft-code-block">
      <figcaption className="md-code-head">
        <span className="md-code-language">{block.language || "text"}</span>
      </figcaption>
      <pre className="draft-code-lines">
        <code>{tones === null ? block.code : <CodeLines lines={tones} />}</code>
      </pre>
    </figure>
  );
}
