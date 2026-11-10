export const HTML_PREVIEW_MAX_CHARS = 512 * 1024;

export type HtmlPreview =
  | { kind: "frame"; srcdoc: string; sandbox: string }
  | { kind: "too-large"; message: string };

/* no network, no navigation out, no forms */
const BASE_CSP =
  "default-src 'none'; img-src data:; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'";

/* sandbox blocks popups, so links go nowhere */
const LINKS_OUT = '<base target="_blank">';

const LINK_NAMES = new Set(["a", "area"]);
const META_NAMES = new Set(["meta"]);
const HREF = /(?<![\w-])href(?=\s*=)/gi;
const REFRESH = /http-equiv\s*=\s*["']?\s*refresh/i;

const isWord = (code: number): boolean =>
  (code >= 48 && code <= 57) ||
  (code >= 65 && code <= 90) ||
  code === 95 ||
  (code >= 97 && code <= 122);

/* tag end per quote state, right to left: linear */
function tagEnds(html: string): Int32Array {
  const n = html.length;
  const plain = new Int32Array(n + 1).fill(-1);
  const dq = new Int32Array(n + 1).fill(-1);
  const sq = new Int32Array(n + 1).fill(-1);

  for (let i = n - 1; i >= 0; i--) {
    const c = html[i];

    const afterQuote = c === '"' ? dq[i + 1]! : sq[i + 1]!;

    if (c === ">") {
      plain[i] = i;
    } else if (c === '"' || c === "'") {
      plain[i] = afterQuote;
    } else {
      plain[i] = plain[i + 1]!;
    }

    dq[i] = c === '"' ? plain[i + 1]! : dq[i + 1]!;
    sq[i] = c === "'" ? plain[i + 1]! : sq[i + 1]!;
  }

  return plain;
}

/* quote-aware tag rewrite in one linear pass */
function mapTags(html: string, names: ReadonlySet<string>, edit: (tag: string) => string): string {
  const ends = tagEnds(html);
  let out = "";
  let copied = 0;
  let i = html.indexOf("<");

  while (i !== -1) {
    let nameEnd = i + 1;

    while (nameEnd < html.length && isWord(html.charCodeAt(nameEnd))) {
      nameEnd++;
    }

    const end = names.has(html.slice(i + 1, nameEnd).toLowerCase()) ? ends[nameEnd]! : -1;

    if (end === -1) {
      i = html.indexOf("<", i + 1);
      continue;
    }

    out += html.slice(copied, i) + edit(html.slice(i, end + 1));
    copied = end + 1;
    i = html.indexOf("<", copied);
  }

  return out + html.slice(copied);
}

/* CSP cannot stop self-navigation */
function withoutNavigation(html: string): string {
  const noRefresh = mapTags(html, META_NAMES, (each) => (REFRESH.test(each) ? "" : each));

  return mapTags(noRefresh, LINK_NAMES, (each) => each.replace(HREF, "data-href"));
}

function policy(scripts: boolean): string {
  return scripts ? `${BASE_CSP}; script-src 'unsafe-inline'` : BASE_CSP;
}

/* never allow-same-origin: frame stays opaque */
function sandboxFor(scripts: boolean): string {
  return scripts ? "allow-scripts" : "";
}

export function buildHtmlPreview(input: {
  text: string;
  truncated: boolean;
  scripts: boolean;
}): HtmlPreview {
  if (input.truncated || input.text.length > HTML_PREVIEW_MAX_CHARS) {
    return {
      kind: "too-large",
      message: `This file is over ${HTML_PREVIEW_MAX_CHARS / 1024} KB, too large to preview. View the source instead.`,
    };
  }

  /* policy meta must precede file content */
  const meta = `<meta http-equiv="Content-Security-Policy" content="${policy(input.scripts)}">`;

  return {
    kind: "frame",
    srcdoc: `<!doctype html>${meta}${LINKS_OUT}${input.scripts ? input.text : withoutNavigation(input.text)}`,
    sandbox: sandboxFor(input.scripts),
  };
}
