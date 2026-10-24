import { createElement, Fragment, type ReactElement } from "react";

import { splitHighlights } from "./search-highlight.ts";

/* plain .ts so node tests can render it */
export function HighlightedText(props: { text: string; query: string }): ReactElement {
  const parts = splitHighlights(props.text, props.query).map((part, index) =>
    part.match
      ? createElement("mark", { key: index, className: "search-mark" }, part.text)
      : createElement("span", { key: index }, part.text),
  );

  return createElement(Fragment, null, ...parts);
}
