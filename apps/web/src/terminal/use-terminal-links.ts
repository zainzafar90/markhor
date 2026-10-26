import { useContext, useEffect, useMemo } from "react";

import { FileLinksContext } from "../file-links/file-links-context.ts";
import { useLatest } from "../ui/use-latest.ts";
import { classifyUrl, detectLinks, type TerminalLink } from "./terminal-links.ts";

export type LinkHandlers = {
  links(line: string): TerminalLink[];
  open(link: TerminalLink): void;
};

/* stable callbacks that always read the chat's current file list */
export function useTerminalLinks(onLoopback: (url: string) => void): LinkHandlers {
  const fileLinks = useContext(FileLinksContext);
  const latest = useLatest({ fileLinks, onLoopback });

  useEffect(() => {
    fileLinks?.want();
  }, [fileLinks]);

  return useMemo(
    () => ({
      links: (line) => detectLinks(line, latest.current.fileLinks?.index ?? null),
      open(link) {
        if (link.kind === "file") {
          latest.current.fileLinks?.openViewer(link.ref);
        } else if (classifyUrl(link.text) === "loopback") {
          latest.current.onLoopback(link.text);
        } else {
          window.open(link.text, "_blank", "noopener,noreferrer");
        }
      },
    }),
    [latest],
  );
}
