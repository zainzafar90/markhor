/* a parsed svg node: a tag, its props as React names, and its children */
export type SvgNode = {
  tag: string;
  props: Record<string, string | Record<string, string>>;
  children: (SvgNode | string)[];
};

/* the only tags the object builders emit; anything else is dropped */
const TAGS: readonly string[] = ["g", "path", "circle", "rect", "text", "clipPath"];

const TOKEN = /<(\/?)([a-zA-Z]+)((?:\s+[^\s=/>]+="[^"]*")*)\s*(\/?)>|([^<]+)/g;

const ATTRIBUTE = /([^\s=/>]+)="([^"]*)"/g;

function camel(name: string): string {
  return name.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase());
}

/* "--a:1;b:2" to { "--a": "1", b: "2" }, with custom properties kept as written */
export function styleOf(text: string): Record<string, string> {
  const style: Record<string, string> = {};

  for (const part of text.split(";")) {
    const at = part.indexOf(":");

    if (at > 0) {
      const name = part.slice(0, at).trim();

      style[name.startsWith("--") ? name : camel(name)] = part.slice(at + 1).trim();
    }
  }

  return style;
}

function propsOf(source: string): SvgNode["props"] {
  const props: SvgNode["props"] = {};

  for (const [, name = "", value = ""] of source.matchAll(ATTRIBUTE)) {
    if (name.startsWith("on")) {
      continue;
    }

    if (name === "style") {
      props.style = styleOf(value);
    } else if (name === "class") {
      props.className = value;
    } else {
      props[name.startsWith("data-") || name.startsWith("aria-") ? name : camel(name)] = value;
    }
  }

  return props;
}

/* a small parser for the markup the builders write: quoted attributes, no comments */
export function parseSvg(markup: string): SvgNode[] {
  const root: SvgNode = { tag: "root", props: {}, children: [] };
  const stack: SvgNode[] = [root];

  for (const match of markup.matchAll(TOKEN)) {
    const [, closing, tag = "", attributes = "", selfClosing, text] = match;
    const top = stack[stack.length - 1];

    if (top === undefined) {
      break;
    }

    if (text !== undefined) {
      if (text.trim() !== "") {
        top.children.push(text);
      }
    } else if (closing === "/") {
      stack.pop();
    } else {
      const node: SvgNode = { tag, props: propsOf(attributes), children: [] };

      /* an unknown tag still takes its place on the stack, so closing tags pair up */
      if (TAGS.includes(tag)) {
        top.children.push(node);
      }

      if (selfClosing !== "/") {
        stack.push(node);
      }
    }
  }

  return root.children.filter((child): child is SvgNode => typeof child !== "string");
}
