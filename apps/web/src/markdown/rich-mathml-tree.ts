import { allowedAttribute, allowedTag, safeClasses, safeStyle } from "./rich-mathml-allow.ts";

/* plain JSON: it crosses the worker boundary */
export type MathNode = {
  tag: string;
  attrs: Record<string, string>;
  style: Record<string, string>;
  children: Array<MathNode | string>;
};

export type MathTree = { kind: "ok"; root: MathNode } | { kind: "invalid"; reason: string };

export const MAX_MATH_DEPTH = 48;

export const MAX_MATH_NODES = 4_000;

const OPEN = /<(\/?)([a-zA-Z][a-zA-Z0-9-]*)((?:\s+[a-zA-Z:-]+="[^"<>]*")*)\s*(\/?)>/y;

const ATTRIBUTE = /\s+([a-zA-Z:-]+)="([^"<>]*)"/g;

const ENTITY = /&(#x[0-9a-fA-F]{1,6}|#\d{1,7}|lt|gt|amp|quot|apos);/g;

const NAMED: Record<string, string> = { lt: "<", gt: ">", amp: "&", quot: '"', apos: "'" };

class Invalid extends Error {}

function decodeEntity(entity: string): string {
  const named = NAMED[entity];

  if (named !== undefined) {
    return named;
  }

  const code = entity.startsWith("#x") ? parseInt(entity.slice(2), 16) : Number(entity.slice(1));
  const surrogate = code >= 0xd800 && code <= 0xdfff;

  if (code < 0x20 || code > 0x10ffff || surrogate) {
    throw new Invalid("a character reference is out of range");
  }

  return String.fromCodePoint(code);
}

function decode(raw: string): string {
  if (/&(?!(?:#x[0-9a-fA-F]{1,6}|#\d{1,7}|lt|gt|amp|quot|apos);)/.test(raw)) {
    throw new Invalid("an unknown entity");
  }

  return raw.replace(ENTITY, (_, entity: string) => decodeEntity(entity));
}

function nodeOf(tag: string, attributes: string): MathNode {
  const node: MathNode = { tag, attrs: {}, style: {}, children: [] };

  for (const match of attributes.matchAll(ATTRIBUTE)) {
    const name = match[1] ?? "";
    const value = decode(match[2] ?? "");

    if (name === "style") {
      node.style = safeStyle(value);
    } else if (name === "class") {
      const classes = safeClasses(value);

      if (classes !== "") {
        node.attrs["class"] = classes;
      }
    } else if (allowedAttribute(name, value)) {
      node.attrs[name] = value;
    }
  }

  return node;
}

function build(markup: string): MathNode {
  const stack: MathNode[] = [];
  let root: MathNode | null = null;
  let count = 0;
  let at = 0;

  while (at < markup.length) {
    if (markup.charAt(at) !== "<") {
      const next = markup.indexOf("<", at);
      const end = next === -1 ? markup.length : next;
      const parent = stack.at(-1);

      if (parent === undefined) {
        throw new Invalid("text outside the formula");
      }

      parent.children.push(decode(markup.slice(at, end)));
      at = end;
      continue;
    }

    OPEN.lastIndex = at;

    const match = OPEN.exec(markup);

    if (match === null) {
      throw new Invalid("a tag that is not plain MathML");
    }

    const [whole, closing = "", tag = "", attributes = "", selfClosing = ""] = match;

    at += whole.length;

    if (closing === "/") {
      const open = stack.pop();

      if (open?.tag !== tag) {
        throw new Invalid("mismatched tags");
      }

      continue;
    }

    if (!allowedTag(tag)) {
      throw new Invalid(`the tag ${tag.slice(0, 20)} is not allowed`);
    }

    count += 1;

    if (count > MAX_MATH_NODES || stack.length >= MAX_MATH_DEPTH) {
      throw new Invalid("the formula is too large");
    }

    const node = nodeOf(tag, attributes);
    const parent = stack.at(-1);

    if (parent === undefined && root !== null) {
      throw new Invalid("more than one root");
    }

    if (parent === undefined) {
      root = node;
    } else {
      parent.children.push(node);
    }

    if (selfClosing !== "/") {
      stack.push(node);
    }
  }

  if (stack.length > 0 || root === null) {
    throw new Invalid("unclosed tags");
  }

  return root;
}

/* the engine's markup becomes plain data, or is refused */
export function parseMathml(markup: string): MathTree {
  try {
    const root = build(markup);

    if (root.tag !== "math" && root.tag !== "span") {
      return { kind: "invalid", reason: "the root is not math" };
    }

    return { kind: "ok", root };
  } catch (error) {
    if (error instanceof Invalid) {
      return { kind: "invalid", reason: error.message };
    }

    throw error;
  }
}
