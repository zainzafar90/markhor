import { createElement, type ReactElement, type ReactNode } from "react";

import type { SvgNode } from "./svg-markup.ts";

function render(node: SvgNode, key: number): ReactElement {
  const children: ReactNode[] = node.children.map((child, index) =>
    typeof child === "string" ? child : render(child, index),
  );

  return createElement(node.tag, { ...node.props, key }, ...children);
}

/* parsed art as real elements: nothing is ever set as markup */
export function SvgNodes(props: { nodes: readonly SvgNode[] }): ReactElement {
  return <>{props.nodes.map((node, index) => render(node, index))}</>;
}
