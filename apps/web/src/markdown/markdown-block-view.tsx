import { lazy, memo, Suspense, type ReactElement } from "react";

import { CodeBlockView } from "./markdown-code-view.tsx";
import { Inlines } from "./markdown-inline-view.tsx";
import type { MdBlock, MdInline, MdListItem } from "./markdown-tree.ts";
import type { WrappedBlock } from "./rich-block-chunk.tsx";
import { LazyDiagram, LazyMathBlock } from "./rich-lazy-views.tsx";
import { TableView } from "./rich-table-view.tsx";

function ListItemView(props: { item: MdListItem }): ReactElement {
  const { task, children } = props.item;

  if (task === "none") {
    return (
      <li>
        <MarkdownBlocks blocks={children} />
      </li>
    );
  }

  return (
    <li className="md-task">
      <input
        type="checkbox"
        className="md-task-box"
        checked={task === "checked"}
        readOnly
        disabled
        aria-label={task === "checked" ? "Done" : "Not done"}
      />
      <MarkdownBlocks blocks={children} />
    </li>
  );
}

function ListView(props: { block: Extract<MdBlock, { kind: "list" }> }): ReactElement {
  const { ordered, start, items } = props.block;
  const children = items.map((item, index) => <ListItemView key={index} item={item} />);

  if (ordered) {
    return (
      <ol className="md-list" start={start ?? undefined}>
        {children}
      </ol>
    );
  }

  return <ul className="md-list">{children}</ul>;
}

const WrappedChunk = lazy(() =>
  import("./rich-block-chunk.tsx").then((module) => ({ default: module.WrappedBlockView })),
);

function renderBlocks(blocks: readonly MdBlock[]): ReactElement {
  return <MarkdownBlocks blocks={blocks} />;
}

function renderInlines(nodes: readonly MdInline[]): ReactElement {
  return <Inlines nodes={nodes} />;
}

/* plain content first; wrapper arrives with its chunk */
function WrappedView(props: { block: WrappedBlock }): ReactElement {
  const { block } = props;
  const plain =
    block.kind === "footnotes" ? block.items.flatMap((item) => item.children) : block.children;

  return (
    <Suspense fallback={<MarkdownBlocks blocks={plain} />}>
      <WrappedChunk block={block} blocks={renderBlocks} inlines={renderInlines} />
    </Suspense>
  );
}

function BlockView(props: { block: MdBlock }): ReactElement {
  const { block } = props;

  switch (block.kind) {
    case "paragraph": {
      return (
        <p className="md-paragraph">
          <Inlines nodes={block.children} />
        </p>
      );
    }
    case "heading": {
      const Heading = `h${block.depth}` as const;

      return (
        <Heading className={`md-heading md-h${block.depth}`}>
          <Inlines nodes={block.children} />
        </Heading>
      );
    }
    case "list": {
      return <ListView block={block} />;
    }
    case "blockquote": {
      return (
        <blockquote className="md-quote">
          <MarkdownBlocks blocks={block.children} />
        </blockquote>
      );
    }
    case "code": {
      return <CodeBlockView block={block} />;
    }
    case "table": {
      return <TableView block={block} />;
    }
    case "thematic_break": {
      return <hr className="md-rule" />;
    }
    case "callout":
    case "details":
    case "footnotes": {
      return <WrappedView block={block} />;
    }
    case "diagram": {
      return <LazyDiagram source={block.source} />;
    }
    case "math": {
      return <LazyMathBlock tex={block.tex} />;
    }
  }
}

/* unchanged blocks keep identity, so memo skips them */
const MemoBlock = memo(BlockView);

export function MarkdownBlocks(props: { blocks: readonly MdBlock[] }): ReactElement {
  return (
    <>
      {props.blocks.map((block, index) => (
        <MemoBlock key={index} block={block} />
      ))}
    </>
  );
}
