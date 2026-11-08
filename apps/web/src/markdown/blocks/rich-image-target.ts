import { safeWebHref } from "../parse/markdown-href.ts";
import { MAX_SOURCE_CHARS } from "../parse/markdown-limits.ts";
import type { MdInline } from "../parse/markdown-tree.ts";

/* reply text is cut here */
const MAX_DATA_IMAGE_CHARS = MAX_SOURCE_CHARS;

const DATA_URL = /^data:/i;

const DATA_RASTER = /^data:image\/(?:png|jpeg|gif|webp);base64,[A-Za-z0-9+/]*={0,2}$/i;

const SCHEME = /^[a-z][a-z0-9+.-]*:/i;

const CONTROL = /\p{Cc}/u;

const FILE_SCHEME = /^file:\/\//i;

function localPath(url: string): string | null {
  const bare = url.replace(FILE_SCHEME, "").replace(/[?#].*$/s, "");

  try {
    const path = decodeURIComponent(bare);

    return path === "" || CONTROL.test(path) ? null : path;
  } catch {
    return null;
  }
}

function inert(alt: string): MdInline {
  return { kind: "image", href: null, alt };
}

export function imageNode(raw: string, alt: string): MdInline {
  const url = raw.trim();

  if (DATA_URL.test(url)) {
    const ok = url.length <= MAX_DATA_IMAGE_CHARS && DATA_RASTER.test(url);

    return ok ? { kind: "data_image", href: url, alt } : inert(alt);
  }

  const remote = SCHEME.test(url) ? safeWebHref(url) : null;

  if (remote !== null) {
    return { kind: "image", href: remote, alt };
  }

  if ((SCHEME.test(url) && !FILE_SCHEME.test(url)) || url.startsWith("//")) {
    return inert(alt);
  }

  const path = localPath(url);

  return path === null ? inert(alt) : { kind: "local_image", path, alt };
}
