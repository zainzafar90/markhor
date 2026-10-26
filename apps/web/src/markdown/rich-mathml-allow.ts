/* MathML Core elements plus the span the engine wraps tags in */
const TAGS: ReadonlySet<string> = new Set([
  "math",
  "span",
  "mrow",
  "mi",
  "mn",
  "mo",
  "mtext",
  "mspace",
  "ms",
  "msup",
  "msub",
  "msubsup",
  "mfrac",
  "msqrt",
  "mroot",
  "munder",
  "mover",
  "munderover",
  "mtable",
  "mtr",
  "mtd",
  "mpadded",
  "mphantom",
  "menclose",
  "mstyle",
  "mmultiscripts",
  "mprescripts",
  "none",
]);

const ATTRIBUTES: ReadonlySet<string> = new Set([
  "accent",
  "columnalign",
  "columnlines",
  "columnspan",
  "depth",
  "display",
  "displaystyle",
  "fence",
  "form",
  "frame",
  "height",
  "largeop",
  "linebreak",
  "linethickness",
  "lspace",
  "mathbackground",
  "mathcolor",
  "mathsize",
  "mathvariant",
  "maxsize",
  "minsize",
  "movablelimits",
  "notation",
  "rowlines",
  "rowspacing",
  "rowspan",
  "rspace",
  "scriptlevel",
  "separator",
  "stretchy",
  "symmetric",
  "voffset",
  "width",
]);

const STYLE_PROPERTIES: ReadonlySet<string> = new Set([
  "background-color",
  "border",
  "border-bottom",
  "border-left",
  "border-right",
  "border-top",
  "color",
  "display",
  "left",
  "margin",
  "margin-bottom",
  "margin-left",
  "margin-right",
  "margin-top",
  "math-depth",
  "math-style",
  "padding",
  "padding-bottom",
  "padding-left",
  "padding-right",
  "padding-top",
  "vertical-align",
  "width",
]);

/* the engine's own class families, plus its named ones */
const CLASS_PREFIXES = ["tml-", "wbk-", "ff-", "chr-"];

const CLASS_NAMES: ReadonlySet<string> = new Set([
  "mathcal",
  "mathscr",
  "menclose",
  "sout",
  "upstrike",
  "downstrike",
  "verticalstrike",
  "horizontalstrike",
  "actuarial",
  "circle-pad",
  "longdiv-top",
  "phasor-bottom",
]);

/* no parentheses: url(), var() and expression() cannot appear */
const SAFE_VALUE = /^[A-Za-z0-9 .,%#+_-]{1,60}$/;

const CLASS_TOKEN = /^[a-z][a-z0-9-]{0,40}$/;

export function allowedTag(tag: string): boolean {
  return TAGS.has(tag);
}

export function allowedAttribute(name: string, value: string): boolean {
  return ATTRIBUTES.has(name) && SAFE_VALUE.test(value);
}

export function safeClasses(value: string): string {
  return value
    .split(/\s+/)
    .filter((token) => CLASS_TOKEN.test(token))
    .filter((token) => CLASS_NAMES.has(token) || CLASS_PREFIXES.some((p) => token.startsWith(p)))
    .join(" ");
}

function camel(property: string): string {
  return property.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase());
}

/* keeps layout declarations; the rest are dropped */
export function safeStyle(value: string): Record<string, string> {
  const style: Record<string, string> = {};

  for (const declaration of value.split(";")) {
    const colon = declaration.indexOf(":");
    const property = declaration.slice(0, colon).trim().toLowerCase();
    const setting = declaration.slice(colon + 1).trim();
    const known = colon > 0 && STYLE_PROPERTIES.has(property) && SAFE_VALUE.test(setting);

    if (known && setting !== "undefined") {
      style[camel(property)] = setting;
    }
  }

  return style;
}
