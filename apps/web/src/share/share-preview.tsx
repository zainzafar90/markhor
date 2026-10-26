import { useMemo, type ReactElement } from "react";

import { formatBytes } from "../attachments/attachment-limits.ts";
import type { ShareExport, ShareFormat } from "../contract/share-contract.ts";
import { buildShareFile, type HtmlRenderer } from "./share-file.ts";
import type { ShareTheme } from "./share-html-style.ts";
import type { RendererState } from "./use-html-renderer.ts";
import type { ShareView } from "./use-share-export.ts";

const MARK = "[redacted]";

/* the hidden values stand out in the text; a part's key is where it starts */
function Highlighted(props: { text: string }): ReactElement {
  const parts = props.text
    .split(MARK)
    .reduce<Array<{ key: number; text: string; marked: boolean }>>((found, text, at) => {
      const last = found.at(-1);

      found.push({
        key: last === undefined ? 0 : last.key + last.text.length + MARK.length,
        text,
        marked: at > 0,
      });
      return found;
    }, []);

  return (
    <>
      {parts.map((part) => (
        <span key={part.key}>
          {part.marked && <mark className="hidden">{MARK}</mark>}
          {part.text}
        </span>
      ))}
    </>
  );
}

function hiddenLine(count: number): string {
  return `${count} ${count === 1 ? "value" : "values"} hidden`;
}

function turnsLine(result: ShareExport): string | null {
  return result.shown_turns < result.turns
    ? `Showing the first ${result.shown_turns} of ${result.turns} turns`
    : null;
}

function ReadyPreview(props: {
  result: ShareExport;
  format: ShareFormat;
  theme: ShareTheme | null;
  html: HtmlRenderer | null;
  stale: boolean;
}): ReactElement {
  const { result, format, theme, html } = props;
  const built = useMemo(
    () => buildShareFile(result, format, theme, html),
    [result, format, theme, html],
  );
  const size =
    built.kind === "ok" ? formatBytes(new TextEncoder().encode(built.file.text).length) : null;
  const cut = turnsLine(result);

  return (
    <div className="share-preview" aria-busy={props.stale}>
      <p className="share-summary" role="status">
        <strong>{hiddenLine(result.hidden)}</strong>
        {size !== null &&
          ` · ${size}${cut === null ? "" : ` of ${formatBytes(result.bytes)} in all`}`}
        {cut !== null && ` · ${cut}`}
      </p>
      {built.kind === "failed" && (
        <p className="form-error" role="alert">
          {built.reason}
        </p>
      )}
      {built.kind === "ok" && format === "markdown" && (
        <pre className="share-text" tabIndex={0} aria-label="Preview of the exported file">
          <Highlighted text={built.file.text} />
        </pre>
      )}
      {built.kind === "ok" && format === "html" && (
        <iframe
          className="share-frame"
          title="Preview of the exported page"
          sandbox=""
          srcDoc={built.file.text}
        />
      )}
    </div>
  );
}

export function SharePreview(props: {
  view: ShareView;
  theme: ShareTheme | null;
  renderer: RendererState;
}): ReactElement {
  const { view, renderer } = props;

  if (view.kind === "failed") {
    return (
      <p className="form-error" role="alert">
        {view.message}
      </p>
    );
  }

  const result = view.kind === "ready" ? view.result : view.last;

  if (result === null) {
    return (
      <p className="share-note" role="status">
        Preparing the preview…
      </p>
    );
  }

  if (renderer.kind === "failed") {
    return (
      <p className="form-error" role="alert">
        {renderer.message}
      </p>
    );
  }

  /* the page builder loads the first time HTML is asked for */
  if (result.body.kind === "items" && renderer.kind === "idle") {
    return (
      <p className="share-note" role="status">
        Preparing the preview…
      </p>
    );
  }

  /* a preview shows the format it was built in, even while the next loads */
  return (
    <ReadyPreview
      result={result}
      format={result.body.kind === "items" ? "html" : "markdown"}
      theme={props.theme}
      html={renderer.kind === "ready" ? renderer.render : null}
      stale={view.kind === "loading"}
    />
  );
}
