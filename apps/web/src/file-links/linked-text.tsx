import { use, useEffect, useMemo, type ReactElement, type ReactNode } from "react";

import { hrefPath } from "./file-href.ts";
import { FileLink } from "./file-link.tsx";
import { resolveFileRef, scanFileRefs } from "./file-link-scan.ts";
import { FileLinksContext, type FileLinks } from "./file-links-context.ts";

/* text with no dot or slash cannot name a path */
const PATH_HINT = /[./]/;

/* the file list loads once something could link */
function useFileLinks(text: string): FileLinks | null {
  const links = use(FileLinksContext);
  const couldLink = links !== null && PATH_HINT.test(text);

  useEffect(() => {
    if (couldLink) {
      links.want();
    }
  }, [couldLink, links]);

  return links;
}

/* tool previews: listed paths become links, the rest stays text */
export function LinkedText(props: { text: string }): ReactElement {
  const index = useFileLinks(props.text)?.index ?? null;
  const parts = useMemo(
    () => (index === null ? null : scanFileRefs(props.text, index)),
    [props.text, index],
  );

  if (parts === null) {
    return <>{props.text}</>;
  }

  return (
    <>
      {parts.map((part, at) =>
        part.kind === "text" ? (
          part.text
        ) : (
          <FileLink key={at} fileRef={part.ref}>
            {part.text}
          </FileLink>
        ),
      )}
    </>
  );
}

export function InlineCode(props: { text: string }): ReactElement {
  const index = useFileLinks(props.text)?.index ?? null;
  const ref = useMemo(
    () => (index === null ? null : resolveFileRef(props.text, index)),
    [props.text, index],
  );
  const code = <code className="md-inline-code">{props.text}</code>;

  return ref === null ? code : <FileLink fileRef={ref}>{code}</FileLink>;
}

/* a Markdown link to a path: a file link when listed, else its text */
export function FilePathLink(props: { href: string; children: ReactNode }): ReactElement {
  const path = hrefPath(props.href);
  const index = useFileLinks(path ?? "")?.index ?? null;
  const ref = useMemo(
    () => (index === null || path === null ? null : resolveFileRef(path, index)),
    [path, index],
  );

  return ref === null ? <>{props.children}</> : <FileLink fileRef={ref}>{props.children}</FileLink>;
}
