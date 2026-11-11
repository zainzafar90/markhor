import { searchUrl, type SearchEngine } from "./preview-search-engines.ts";
import { encodeAddressSpaces, isSearchText } from "./preview-search-text.ts";

type Go = (address: string) => string | null;

/* search typed text, else open as an address */
export function submitTyped(
  text: string,
  engine: SearchEngine,
  go: Go,
  openExternal: (url: string) => void,
): string | null {
  const search = isSearchText(text);
  const url = search ? searchUrl(engine, text.trim()) : null;

  if (url === null) {
    return go(search ? text : encodeAddressSpaces(text));
  }

  openExternal(url);

  return null;
}
