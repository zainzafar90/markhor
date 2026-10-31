const LINK_PROTOCOLS = new Set(["http:", "https:", "mailto:"]);

const WEB_PROTOCOLS = new Set(["http:", "https:"]);

function allowed(raw: string, protocols: ReadonlySet<string>): string | null {
  /* relative or malformed URLs never become links */
  if (!URL.canParse(raw.trim())) {
    return null;
  }

  const url = new URL(raw.trim());

  return protocols.has(url.protocol) ? url.href : null;
}

export function safeLinkHref(raw: string): string | null {
  return allowed(raw, LINK_PROTOCOLS);
}

/* images, and links from people we do not trust */
export function safeWebHref(raw: string | null): string | null {
  return raw === null ? null : allowed(raw, WEB_PROTOCOLS);
}
