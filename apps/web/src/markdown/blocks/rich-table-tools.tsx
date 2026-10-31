import type { ReactElement, RefObject } from "react";

import type { MdBlock } from "../parse/markdown-tree.ts";
import { RichCopyButton } from "../code/rich-copy-button.tsx";
import { useClipped } from "./rich-table-clipped.ts";
import { tableCsv, tableMarkdown } from "./rich-table-text.ts";

/* header bar loads after the table */
export function TableTools(props: {
  block: Extract<MdBlock, { kind: "table" }>;
  wrap: RefObject<HTMLElement | null>;
  fit: boolean;
  onFit(fit: boolean): void;
}): ReactElement {
  const { block, fit } = props;
  const clipped = useClipped(props.wrap);

  return (
    <>
      <RichCopyButton label="Copy as Markdown" getText={() => tableMarkdown(block)} />
      <RichCopyButton label="Copy as CSV" getText={() => tableCsv(block)} />
      {(clipped || fit) && (
        <button
          type="button"
          className="md-code-action"
          aria-pressed={fit}
          onClick={() => props.onFit(!fit)}
        >
          Wrap
        </button>
      )}
    </>
  );
}
