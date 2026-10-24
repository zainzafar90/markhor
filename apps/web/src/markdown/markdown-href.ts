const LINK_PROTOCOLS = new Set(["http:", "https:", "mailto:"]);

const IMAGE_PROTOCOLS = new Set(["http:", "https:"]);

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

export function safeImageHref(raw: string): string | null {
  return allowed(raw, IMAGE_PROTOCOLS);
}
