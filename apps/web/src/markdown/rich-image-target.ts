import { safeImageHref } from "./markdown-href.ts";
import type { MdInline } from "./markdown-tree.ts";

/* 1 MiB of bytes as base64 */
export const MAX_DATA_IMAGE_CHARS = 1_398_200;

const DATA_URL = /^data:/i;

const DATA_RASTER = /^data:image\/(?:png|jpeg|gif|webp);base64,[A-Za-z0-9+/]*={0,2}$/i;

const SCHEME = /^[a-z][a-z0-9+.-]*:/i;

const CONTROL = /\p{Cc}/u;

const FILE_SCHEME = /^file:\/\//i;

/* a listed path is checked later; this only cleans the text */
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

/* what an image URL may become; nothing here fetches */
export function imageNode(raw: string, alt: string): MdInline {
  const url = raw.trim();

  if (DATA_URL.test(url)) {
    const ok = url.length <= MAX_DATA_IMAGE_CHARS && DATA_RASTER.test(url);

    return ok ? { kind: "data_image", href: url, alt } : inert(alt);
  }

  const remote = SCHEME.test(url) ? safeImageHref(url) : null;

  if (remote !== null) {
    return { kind: "image", href: remote, alt };
  }

  if ((SCHEME.test(url) && !FILE_SCHEME.test(url)) || url.startsWith("//")) {
    return inert(alt);
  }

  const path = localPath(url);

  return path === null ? inert(alt) : { kind: "local_image", path, alt };
}
