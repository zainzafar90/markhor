import { parseAddress } from "../preview-address.ts";

const MAX_QUERY = 500;
const SCHEME_LIKE = /^[a-z][a-z\d+.-]*:/i;
const PORT_OR_PATH = /^(?:[/:]|\d)/;

const PATH_OR_PORT_FIRST = /^(?:\/|:?\d+(?=[/?#]))/;
const HOST_END = /[/?#]/;
const HOST_SHAPED = /^(?:localhost|\[[\d:a-f]+\]|[^\s:]+:\d+|[^\s:]*\.[^\s:]*)(?::\d+)?$/i;

function isAddressShaped(text: string): boolean {
  if (/^[a-z][a-z\d+.-]*:\/\//i.test(text)) {
    return true;
  }

  if (PATH_OR_PORT_FIRST.test(text)) {
    return true;
  }

  return HOST_SHAPED.test(text.split(HOST_END)[0] ?? "");
}

export function encodeAddressSpaces(text: string): string {
  return text.trim().replace(/\s+/g, "%20");
}

/* true when typed text is not an address */
export function isSearchText(input: string): boolean {
  const text = input.trim();

  if (text === "" || text.length > MAX_QUERY) {
    return false;
  }

  if (/\s/.test(text)) {
    return !isAddressShaped(text);
  }

  if (PORT_OR_PATH.test(text)) {
    return false;
  }

  if (SCHEME_LIKE.test(text) && !/^localhost:|^[^/]+:\d/i.test(text)) {
    return false;
  }

  return parseAddress(text).kind === "invalid";
}
