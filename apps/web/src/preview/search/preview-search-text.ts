import { parseAddress } from "../preview-address.ts";

const MAX_QUERY = 500;
const SCHEME_LIKE = /^[a-z][a-z\d+.-]*:/i;
const PORT_OR_PATH = /^(?:[/:]|\d)/;

/* true when typed text is not an address */
export function isSearchText(input: string): boolean {
  const text = input.trim();

  if (text === "" || text.length > MAX_QUERY) {
    return false;
  }

  if (/\s/.test(text)) {
    return true;
  }

  if (PORT_OR_PATH.test(text)) {
    return false;
  }

  if (SCHEME_LIKE.test(text) && !/^localhost:|^[^/]+:\d/i.test(text)) {
    return false;
  }

  return parseAddress(text).kind === "invalid";
}
