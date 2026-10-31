import type { ReactElement, ReactNode } from "react";

import type { MdBlock, MdInline } from "../parse/markdown-tree.ts";
import { CalloutView } from "./rich-callout-view.tsx";
import { DetailsView } from "./rich-details-view.tsx";
import { FootnotesView } from "./rich-footnotes-view.tsx";

export type WrappedKind = "callout" | "details" | "footnotes";

export type WrappedBlock = Extract<MdBlock, { kind: WrappedKind }>;

/* parent passes renderers: avoids an import cycle */
export function WrappedBlockView(props: {
  block: WrappedBlock;
  blocks(blocks: readonly MdBlock[]): ReactNode;
  inlines(nodes: readonly MdInline[]): ReactNode;
}): ReactElement {
  const { block } = props;

  switch (block.kind) {
    case "callout": {
      return <CalloutView variant={block.variant}>{props.blocks(block.children)}</CalloutView>;
    }
    case "details": {
      return (
        <DetailsView summary={props.inlines(block.summary)}>
          {props.blocks(block.children)}
        </DetailsView>
      );
    }
    case "footnotes": {
      const rows = block.items.map((item) => ({
        number: item.number,
        id: item.id,
        body: props.blocks(item.children),
      }));

      return <FootnotesView rows={rows} />;
    }
  }
}
