export const HTML_PREVIEW_MAX_CHARS = 512 * 1024;

export type HtmlPreview =
  | { kind: "frame"; srcdoc: string; sandbox: string }
  | { kind: "too-large"; message: string };

/* no network, no navigation out, no forms */
const BASE_CSP =
  "default-src 'none'; img-src data:; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'";

/* sandbox blocks popups, so links go nowhere */
const LINKS_OUT = '<base target="_blank">';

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
    srcdoc: `<!doctype html>${meta}${LINKS_OUT}${input.text}`,
    sandbox: sandboxFor(input.scripts),
  };
}
