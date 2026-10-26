import { memo, type ReactElement } from "react";

import { CodeBlockView } from "./markdown-code-view.tsx";
import { Inlines } from "./markdown-inline-view.tsx";
import type { MdBlock, MdListItem } from "./markdown-tree.ts";
import { CalloutView } from "./rich-callout-view.tsx";
import { DetailsView } from "./rich-details-view.tsx";
import { FootnotesView } from "./rich-footnotes-view.tsx";
import { RichSourceBlock } from "./rich-lazy-views.tsx";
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
    case "callout": {
      return (
        <CalloutView variant={block.variant}>
          <MarkdownBlocks blocks={block.children} />
        </CalloutView>
      );
    }
    case "details": {
      return (
        <DetailsView summary={<Inlines nodes={block.summary} />}>
          <MarkdownBlocks blocks={block.children} />
        </DetailsView>
      );
    }
    case "footnotes": {
      const rows = block.items.map((item) => ({
        number: item.number,
        id: item.id,
        body: <MarkdownBlocks blocks={item.children} />,
      }));

      return <FootnotesView rows={rows} />;
    }
    case "diagram": {
      return <RichSourceBlock kind="diagram" source={block.source} />;
    }
    case "math": {
      return <RichSourceBlock kind="math" source={block.tex} />;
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
