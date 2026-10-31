import { memo, type ClipboardEvent, type ReactElement } from "react";

import "temml/dist/Temml-Local.css";
import "../../styles/rich-math.css";
import { RichCopyButton } from "../code/rich-copy-button.tsx";
import { copiedTex } from "./rich-math-copy.ts";
import { useMath } from "./rich-math-hook.ts";
import { MathmlView } from "./rich-mathml-view.tsx";
import { useRichSourceMatch } from "../parse/rich-source-find.ts";

/* failed formula shows as code, not an error */
function Source(props: { tex: string; reason: string | null; block: boolean }): ReactElement {
  return (
    <code
      className={props.block ? "md-math-failed" : "md-inline-code md-math-failed"}
      title={props.reason ?? undefined}
    >
      {props.tex}
    </code>
  );
}

function copyTex(event: ClipboardEvent<HTMLElement>, tex: string): void {
  const selection = window.getSelection();
  const picked = selection && { anchor: selection.anchorNode, focus: selection.focusNode };
  const text = copiedTex(event.currentTarget, picked, tex);

  if (text !== null) {
    event.clipboardData.setData("text/plain", text);
    event.preventDefault();
  }
}

function Drawn(props: { tex: string; display: boolean; block: boolean }): ReactElement {
  const state = useMath(props.tex, props.display);
  const matched = useRichSourceMatch(props.tex);

  if (matched) {
    return <Source tex={props.tex} reason={null} block={props.block} />;
  }

  if (state.kind === "ok") {
    return <MathmlView root={state.root} />;
  }

  const reason = state.kind === "loading" ? null : state.message;

  return <Source tex={props.tex} reason={reason} block={props.block} />;
}

export const MathBlock = memo(function MathBlock(props: { tex: string }): ReactElement {
  return (
    <div
      className="md-math-block"
      data-reply-source={props.tex}
      onCopy={(event) => copyTex(event, props.tex)}
    >
      <Drawn tex={props.tex} display block />
      <span className="md-math-copy">
        <RichCopyButton label="Copy TeX" getText={() => props.tex} />
      </span>
    </div>
  );
});

export const MathInline = memo(function MathInline(props: {
  tex: string;
  display: boolean;
}): ReactElement {
  return (
    <span
      className="md-math-inline"
      data-reply-source={props.tex}
      onCopy={(event) => copyTex(event, props.tex)}
    >
      <Drawn tex={props.tex} display={props.display} block={false} />
    </span>
  );
});
