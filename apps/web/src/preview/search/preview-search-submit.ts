import { searchUrl, type SearchEngine } from "./preview-search-engines.ts";
import { isSearchText } from "./preview-search-text.ts";

type Go = (address: string) => string | null;

/* search typed text, else open as an address */
export function submitTyped(
  text: string,
  engine: SearchEngine,
  go: Go,
  openExternal: (url: string) => void,
): string | null {
  const url = isSearchText(text) ? searchUrl(engine, text.trim()) : null;

  if (url === null) {
    return go(text);
  }

  openExternal(url);

  return null;
}
