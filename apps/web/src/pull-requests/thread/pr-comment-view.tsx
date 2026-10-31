import type { ReactElement } from "react";

import { MarkdownText } from "../../markdown/blocks/markdown-text.tsx";
import { safeWebHref } from "../../markdown/parse/markdown-href.ts";
import { ageText } from "../pane/pr-format.ts";

export function PrBody(props: { slot: string; text: string; cut: boolean }): ReactElement {
  return (
    <>
      <MarkdownText slot={props.slot} text={props.text} streaming={false} untrusted />
      {props.cut && <p className="panel-muted">This text was cut; see the rest on GitHub.</p>}
    </>
  );
}

export function PrAuthorLine(props: {
  author: string;
  bot: boolean;
  at: string;
  url: string | null;
  now: number;
  extra?: string;
}): ReactElement {
  const href = safeWebHref(props.url);
  const when = ageText(props.at, props.now);

  return (
    <p className="pr-byline">
      <strong>{props.author}</strong>
      {props.bot && <span className="pr-tag">bot</span>}
      {props.extra && <span className="pr-tag">{props.extra}</span>}
      <span className="panel-muted">
        {href ? (
          <a href={href} target="_blank" rel="noreferrer">
            {when}
          </a>
        ) : (
          when
        )}
      </span>
    </p>
  );
}
