import { createElement, type CSSProperties, type ReactElement, type ReactNode } from "react";

import type { MathNode } from "./rich-mathml-tree.ts";

function propsOf(node: MathNode, key: number): Record<string, string | number | CSSProperties> {
  const { class: className, ...rest } = node.attrs;
  const props: Record<string, string | number | CSSProperties> = { ...rest, key };

  if (className !== undefined) {
    props["className"] = className;
  }

  if (Object.keys(node.style).length > 0) {
    props["style"] = node.style;
  }

  return props;
}

function element(node: MathNode | string, key: number): ReactNode {
  if (typeof node === "string") {
    return node;
  }

  return createElement(node.tag, propsOf(node, key), ...node.children.map(element));
}

/* the sanitized tree becomes elements; no HTML string is inserted */
export function MathmlView(props: { root: MathNode }): ReactElement {
  return <>{element(props.root, 0)}</>;
}
