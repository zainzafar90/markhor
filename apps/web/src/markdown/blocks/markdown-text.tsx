import { useMemo, type ReactElement } from "react";

import { withTail } from "../streaming/markdown-tail.ts";
import { untrustedBlocks } from "../parse/markdown-untrusted.ts";
import type { MdDocument } from "../parse/markdown-tree.ts";
import { useParsedMarkdown } from "./use-parsed-markdown.ts";
import { WindowedBlocks } from "../window/windowed-blocks.tsx";
import { MarkdownFootnoteContext } from "../rich/rich-footnote-link.ts";

function ParsedBody(props: {
  doc: MdDocument;
  parsedLength: number;
  text: string;
  untrusted: boolean;
  streaming: boolean;
}): ReactElement {
  const { doc, parsedLength, text, untrusted, streaming } = props;
  const kept = parsedLength - doc.omitted;
  const tail = doc.omitted > 0 ? "" : text.slice(parsedLength);
  const blocks = useMemo(() => {
    const tailed = withTail(doc, tail, text.slice(0, parsedLength));

    return untrusted ? untrustedBlocks(tailed) : tailed;
  }, [doc, tail, text, parsedLength, untrusted]);

  return (
    <>
      <WindowedBlocks blocks={blocks} streaming={streaming} />
      {doc.omitted > 0 && (
        <>
          <p className="md-omitted">This reply is long; the rest is shown as plain text.</p>
          <div className="markdown-plain" dir="auto">
            {text.slice(kept)}
          </div>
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
  /* text from other people: no automatic loads */
  untrusted?: boolean;
}): ReactElement {
  const { slot, text, streaming, untrusted = false } = props;
  const parsed = useParsedMarkdown(slot, text, streaming);

  if (parsed === null || !text.startsWith(parsed.text)) {
    return (
      <div className="markdown-plain" dir="auto">
        {text}
      </div>
    );
  }

  return (
    <MarkdownFootnoteContext value={slot}>
      <div className="markdown">
        <ParsedBody
          doc={parsed.doc}
          parsedLength={parsed.text.length}
          text={text}
          untrusted={untrusted}
          streaming={streaming}
        />
      </div>
    </MarkdownFootnoteContext>
  );
}
