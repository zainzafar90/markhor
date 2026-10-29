import { createElement, type ReactElement, type ReactNode } from "react";

import type { HeroNode } from "./hero-node.ts";

function render(node: HeroNode, key: number): ReactElement {
  const kids: ReactNode[] = (node.children ?? []).map((child, index) => render(child, index));

  if (node.text !== undefined) {
    kids.push(node.text);
  }

  return createElement(node.tag, { ...node.attrs, key }, ...kids);
}

export function HeroNodes(props: { nodes: readonly HeroNode[] }): ReactElement {
  return <>{props.nodes.map((node, index) => render(node, index))}</>;
}
