const NAMED: Readonly<Record<string, string>> = {
  amp: "&",
  lt: "<",
  gt: ">",
  quot: '"',
  apos: "'",
};

function codePoint(value: number): string {
  return value > 0 && value <= 0x10ffff && !(value >= 0xd800 && value <= 0xdfff)
    ? String.fromCodePoint(value)
    : "";
}

/* output is plain text, never markup */
export function decodeEntities(text: string): string {
  return text.replace(/&(#x[0-9a-fA-F]{1,6}|#[0-9]{1,7}|[a-z]{2,4});/g, (whole, body: string) => {
    if (body.startsWith("#x")) {
      return codePoint(Number.parseInt(body.slice(2), 16));
    }

    if (body.startsWith("#")) {
      return codePoint(Number.parseInt(body.slice(1), 10));
    }

    return NAMED[body] ?? whole;
  });
}

export function elements(xml: string, tag: string): { attrs: string; inner: string }[] {
  const found: { attrs: string; inner: string }[] = [];
  const pattern = new RegExp(`<${tag}(\\s[^>]*?)?(?:/>|>([\\s\\S]*?)</${tag}>)`, "g");

  for (const match of xml.matchAll(pattern)) {
    found.push({ attrs: match[1] ?? "", inner: match[2] ?? "" });
  }

  return found;
}

export function attribute(attrs: string, name: string): string | null {
  const match = new RegExp(`(?:^|\\s)${name}="([^"]*)"`).exec(attrs);

  return match === null ? null : decodeEntities(match[1] ?? "");
}

export function textOf(xml: string, tag: string): string {
  return elements(xml, tag)
    .map((element) => decodeEntities(element.inner))
    .join("");
}
