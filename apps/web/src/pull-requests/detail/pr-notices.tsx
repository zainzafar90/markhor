import type { ReactElement } from "react";

import { ExternalIcon } from "../../art/arrow-icons.tsx";
import { useNow } from "../../conversations/use-now.ts";
import type { PrCut, PrFailure } from "../../contract/git/pull-request-facts-contract.ts";
import { safeWebHref } from "../../markdown/parse/markdown-href.ts";
import { sectionFailureText } from "../pane/pr-failure-text.ts";
import { cutText } from "../pane/pr-format.ts";

export function CutNote(props: { label: string; cut: PrCut; url: string }): ReactElement | null {
  const text = cutText(props.label, props.cut);
  const href = safeWebHref(props.url);

  if (text === null) {
    return null;
  }

  return (
    <p className="diff-notice" role="note">
      {text}.{" "}
      {href && (
        <a href={href} target="_blank" rel="noreferrer">
          See all on GitHub <ExternalIcon />
        </a>
      )}
    </p>
  );
}

export function SectionFailure(props: {
  label: string;
  failure: PrFailure;
  envLabel: string;
}): ReactElement {
  const now = useNow();
  const text = sectionFailureText(props.label, props.failure, {
    envLabel: props.envLabel,
    now,
  });

  return (
    <p className="pr-failure" role="alert">
      {text}
    </p>
  );
}

export function MovedBanner(props: { onReload(): void }): ReactElement {
  return (
    <p className="diff-notice pr-moved" role="status">
      New commits since you opened this.{" "}
      <button type="button" className="button small" onClick={props.onReload}>
        Reload
      </button>
    </p>
  );
}

export function StaleNote(props: { what: string; onReload(): void }): ReactElement {
  return (
    <p className="diff-notice" role="status">
      These {props.what} belong to newer commits than the ones you opened.{" "}
      <button type="button" className="button small" onClick={props.onReload}>
        Reload
      </button>
    </p>
  );
}
