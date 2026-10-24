import { memo, type ReactElement } from "react";

import { CodeBlockView } from "./markdown-code-view.tsx";
import { Inlines } from "./markdown-inline-view.tsx";
import type { MdBlock, MdInline, MdListItem, TableAlign } from "./markdown-tree.ts";

function alignClass(align: TableAlign | undefined): string | undefined {
  return align ? `md-align-${align}` : undefined;
}

function TableView(props: { block: Extract<MdBlock, { kind: "table" }> }): ReactElement {
  const { align, head, rows } = props.block;

  function cells(row: readonly MdInline[][], Cell: "th" | "td"): ReactElement[] {
    return row.map((cell, index) => (
      <Cell key={index} className={alignClass(align[index])}>
        <Inlines nodes={cell} />
      </Cell>
    ));
  }

  return (
    <div className="md-table-wrap">
      <table className="md-table">
        <thead>
          <tr>{cells(head, "th")}</tr>
        </thead>
        <tbody>
          {rows.map((row, index) => (
            <tr key={index}>{cells(row, "td")}</tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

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
