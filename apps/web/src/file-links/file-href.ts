const FILE_SCHEME = "file://";

/* the path a Markdown href may name; the file list still decides */
export function hrefPath(href: string): string | null {
  const raw = href.trim();
  const body = raw.startsWith(FILE_SCHEME) ? raw.slice(FILE_SCHEME.length) : raw;

  try {
    return decodeURIComponent(body);
  } catch {
    return null;
  }
}
