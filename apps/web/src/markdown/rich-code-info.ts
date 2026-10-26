const TITLE = /(?:^|\s)(?:title|file)=(?:"([^"]{1,200})"|'([^']{1,200})'|([^\s"']{1,200}))/;

const CONTROL = /\p{Cc}/gu;

/* the filename title from a fence info string, or null */
export function fenceTitle(meta: string | null | undefined): string | null {
  const match = meta ? TITLE.exec(meta) : null;
  const raw = match?.[1] ?? match?.[2] ?? match?.[3] ?? "";
  const title = raw.replace(CONTROL, "").trim();

  return title === "" ? null : title;
}
