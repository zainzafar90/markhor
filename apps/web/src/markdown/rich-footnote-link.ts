import { createContext } from "react";

export const MarkdownFootnoteContext = createContext("markdown");

export function footnoteLink(scope: string, number: number): { id: string; href: string } {
  const id = `${scope}-footnote-${number}`;

  return { id, href: `#${encodeURIComponent(id)}` };
}
