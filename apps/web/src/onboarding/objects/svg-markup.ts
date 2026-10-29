export type SvgNode = {
  tag: string;
  props: Record<string, string>;
  children: (SvgNode | string)[];
};

const TAGS: readonly string[] = ["g", "path", "circle", "rect", "text", "clipPath"];

/* only these attributes pass; style and links never do */
const ATTRIBUTES: readonly string[] = [
  "d",
  "cx",
  "cy",
  "r",
  "x",
  "y",
  "width",
  "height",
  "rx",
  "fill",
  "stroke",
  "transform",
  "opacity",
  "stroke-width",
  "fill-opacity",
  "font-family",
  "font-size",
  "text-anchor",
  "clip-path",
];

const TOKEN = /<(\/?)([a-zA-Z]+)((?:\s+[^\s=/>]+="[^"]*")*)\s*(\/?)>|([^<]+)/g;

const ATTRIBUTE = /([^\s=/>]+)="([^"]*)"/g;

const PLAIN = /^[\w\s.,#%()+-]*$/;

const NAME = /^[\w\s-]*$/;

const LOCAL_CLIP = /^url\(#[\w-]+\)$/;

export function allowed(name: string, value: string): boolean {
  if (name === "class" || name === "id") {
    return NAME.test(value);
  }

  if (name.startsWith("data-")) {
    return /^[\w.-]*$/.test(value);
  }

  if (name === "clip-path") {
    return LOCAL_CLIP.test(value);
  }

  return ATTRIBUTES.includes(name) && PLAIN.test(value) && !value.includes("url(");
}

function camel(name: string): string {
  return name.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase());
}

function propsOf(source: string): SvgNode["props"] {
  const props: SvgNode["props"] = {};

  for (const [, name = "", value = ""] of source.matchAll(ATTRIBUTE)) {
    if (!allowed(name, value)) {
      continue;
    }

    if (name === "class") {
      props.className = value;
    } else {
      props[name.startsWith("data-") ? name : camel(name)] = value;
    }
  }

  return props;
}

/* never feed it external strings */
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
