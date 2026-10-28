export interface OtherServerLink {
  link: string;
  host: string;
}

/* a pairing link whose server is not this page's */
export function readOtherServerLink(text: string, currentOrigin: string): OtherServerLink | null {
  const link = text.trim();

  if (!/^https?:\/\//i.test(link)) {
    return null;
  }

  let url: URL;

  try {
    url = new URL(link);
  } catch {
    return null;
  }

  if (url.origin === currentOrigin) {
    return null;
  }

  const fragment = new URLSearchParams(url.hash.slice(1));
  const code = fragment.get("pair")?.trim() ?? "";
  const token = fragment.get("token")?.trim() ?? "";

  return code === "" && token === "" ? null : { link, host: url.host };
}
