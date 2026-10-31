const FILE_SCHEME = "file://";

/* file list still decides whether it links */
export function hrefPath(href: string): string | null {
  const raw = href.trim();
  const body = raw.startsWith(FILE_SCHEME) ? raw.slice(FILE_SCHEME.length) : raw;

  try {
    return decodeURIComponent(body);
  } catch {
    return null;
  }
}
