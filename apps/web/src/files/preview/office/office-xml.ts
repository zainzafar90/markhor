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

type Element = { attrs: string; inner: string };

/* forward-only: each byte is scanned once */
export function elements(xml: string, tag: string): Element[] {
  const found: Element[] = [];
  const open = `<${tag}`;
  const close = `</${tag}>`;
  let at = 0;
  let closeMissing = false;

  for (;;) {
    const start = xml.indexOf(open, at);
    const head = start + open.length;

    if (start < 0) {
      return found;
    }

    const next = xml[head] ?? "";
    const named = next === ">" || next === "/" || /\s/.test(next);
    const gt = named ? xml.indexOf(">", head) : -1;

    if (named && gt < 0) {
      return found;
    }

    if (!named || (next === "/" && gt !== head + 1)) {
      at = head;
      continue;
    }

    const attrs = xml.slice(head, gt);

    if (next === "/" || attrs.endsWith("/")) {
      found.push({ attrs: next === "/" ? "" : attrs.slice(0, -1), inner: "" });
      at = gt + 1;
      continue;
    }

    const end = closeMissing ? -1 : xml.indexOf(close, gt + 1);

    if (end < 0) {
      closeMissing = true;
      at = gt + 1;
      continue;
    }

    found.push({ attrs, inner: xml.slice(gt + 1, end) });
    at = end + close.length;
  }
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
