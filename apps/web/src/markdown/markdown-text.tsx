import { useMemo, type ReactElement } from "react";

import { MarkdownBlocks } from "./markdown-block-view.tsx";
import { withTail } from "./markdown-tail.ts";
import type { MdDocument } from "./markdown-tree.ts";
import { useParsedMarkdown } from "./use-parsed-markdown.ts";

function ParsedBody(props: { doc: MdDocument; parsedLength: number; text: string }): ReactElement {
  const { doc, parsedLength, text } = props;
  const kept = parsedLength - doc.omitted;
  const tail = doc.omitted > 0 ? "" : text.slice(parsedLength);
  const blocks = useMemo(
    () => withTail(doc.blocks, tail, text.slice(0, parsedLength)),
    [doc, tail, text, parsedLength],
  );

  return (
    <>
      <MarkdownBlocks blocks={blocks} />
      {doc.omitted > 0 && (
        <>
          <p className="md-omitted">This reply is long; the rest is shown as plain text.</p>
          <div className="markdown-plain">{text.slice(kept)}</div>
        </>
      )}
    </>
  );
}

/* plain text first; the parsed tree swaps in */
export function MarkdownText(props: {
  slot: string;
  text: string;
  streaming: boolean;
}): ReactElement {
  const { slot, text, streaming } = props;
  const parsed = useParsedMarkdown(slot, text, streaming);

  if (parsed === null || !text.startsWith(parsed.text)) {
    return <div className="markdown-plain">{text}</div>;
  }

  return (
    <div className="markdown">
      <ParsedBody doc={parsed.doc} parsedLength={parsed.text.length} text={text} />
    </div>
  );
}
