export type PasteNode =
  | { kind: "text"; text: string }
  | { kind: "element"; tag: string; attrs: Record<string, string>; children: PasteNode[] };

const KEPT_ATTRS = ["href", "start", "class", "data-language", "align", "checked", "type"];
const MAX_NODES = 20_000;
const MAX_DEPTH = 64;

type DomLike = {
  nodeType: number;
  textContent: string | null;
  childNodes: ArrayLike<DomLike>;
  localName?: string;
  getAttribute?(name: string): string | null;
  hasAttribute?(name: string): boolean;
};

/* tags, text, few attributes; null if over budget */
export function fromDom(root: DomLike): PasteNode[] | null {
  let budget = MAX_NODES;
  let exhausted = false;

  function walk(node: DomLike, depth: number): PasteNode[] {
    if (budget-- <= 0 || depth > MAX_DEPTH) {
      exhausted = true;
      return [];
    }

    if (node.nodeType === 3) {
      return [{ kind: "text", text: node.textContent ?? "" }];
    }

    if (node.nodeType !== 1 || !node.getAttribute || !node.hasAttribute) {
      return [];
    }

    const attrs: Record<string, string> = {};

    for (const name of KEPT_ATTRS) {
      if (node.hasAttribute(name)) {
        attrs[name] = node.getAttribute(name) ?? "";
      }
    }

    const children = Array.from(node.childNodes).flatMap((child) => walk(child, depth + 1));

    return [{ kind: "element", tag: (node.localName ?? "").toLowerCase(), attrs, children }];
  }

  const nodes = Array.from(root.childNodes).flatMap((child) => walk(child, 0));

  return exhausted ? null : nodes;
}

export function textOf(node: PasteNode): string {
  if (node.kind === "text") {
    return node.text;
  }

  return node.tag === "br" ? "\n" : node.children.map(textOf).join("");
}
