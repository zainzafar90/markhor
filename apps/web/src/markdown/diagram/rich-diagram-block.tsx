import {
  memo,
  useEffect,
  useMemo,
  useLayoutEffect,
  useRef,
  useState,
  type ReactElement,
} from "react";

import "../../styles/rich-diagram.css";
import { RichCopyButton } from "../code/rich-copy-button.tsx";
import { svgDataUrl } from "./rich-diagram-guard.ts";
import { useDiagramDraw, useNearViewport, type DrawState } from "./rich-diagram-hooks.ts";
import { DiagramZoomDialog } from "./rich-diagram-zoom.tsx";
import { useDiagramTheme } from "../rich/rich-theme-watch.ts";
import { useRichSourceMatch } from "../parse/rich-source-find.ts";

function Picture(props: {
  state: Extract<DrawState, { kind: "drawn" }>;
  held: number | null;
  onLoaded(): void;
  onOpen(): void;
}): ReactElement {
  const { state } = props;
  const url = useMemo(() => svgDataUrl(state.svg), [state.svg]);

  return (
    <div className="rich-diagram-body" style={{ minHeight: props.held ?? undefined }}>
      <button
        type="button"
        className="rich-diagram-open"
        aria-label="Open diagram full screen"
        onClick={props.onOpen}
      >
        {
          <img
            className="rich-diagram-img"
            src={url}
            alt="Diagram"
            ref={(img) => img?.style.setProperty("--diagram-width", String(state.width ?? 0))}
            onLoad={props.onLoaded}
          />
        }
      </button>
    </div>
  );
}

/* source string prop: reparses never redraw */
export const DiagramBlock = memo(function DiagramBlock(props: { source: string }): ReactElement {
  const { source } = props;
  const figure = useRef<HTMLElement>(null);
  const near = useNearViewport(figure);
  const state = useDiagramDraw(source, useDiagramTheme(), near);
  const [wantSource, setWantSource] = useState(false);
  const [zoomed, setZoomed] = useState(false);
  const matched = useRichSourceMatch(source);
  const showSource = wantSource || matched || state.kind !== "drawn";
  const pre = useRef<HTMLPreElement | null>(null);
  const [held, setHeld] = useState<number | null>(null);

  /* source holds height while the picture loads */
  useLayoutEffect(() => {
    if (showSource && pre.current !== null) {
      setHeld(pre.current.offsetHeight);
    }
  }, [showSource]);

  useEffect(() => {
    const element = figure.current;

    /* bench counts renders here */
    if (element !== null) {
      element.dataset["renders"] = String(Number(element.dataset["renders"] ?? 0) + 1);
    }
  });

  return (
    <figure
      className="rich-diagram"
      ref={figure}
      data-diagram={state.kind}
      data-reply-source={source}
    >
      <figcaption className="md-code-head">
        <span className="rich-diagram-tabs" role="group" aria-label="Diagram view">
          <button
            type="button"
            className="md-code-action rich-diagram-tab"
            aria-pressed={!showSource}
            disabled={state.kind !== "drawn"}
            onClick={() => setWantSource(false)}
          >
            Diagram
          </button>
          <button
            type="button"
            className="md-code-action rich-diagram-tab"
            aria-pressed={showSource}
            onClick={() => setWantSource(true)}
          >
            Source
          </button>
        </span>
        <RichCopyButton label="Copy" getText={() => source} />
      </figcaption>
      {showSource ? (
        <pre className="md-code-pre" ref={pre}>
          <code>{source}</code>
        </pre>
      ) : (
        state.kind === "drawn" && (
          <Picture
            state={state}
            held={held}
            onLoaded={() => setHeld(null)}
            onOpen={() => setZoomed(true)}
          />
        )
      )}
      {state.kind === "failed" && (
        <p className="rich-diagram-note" role="status">
          Couldn't draw this diagram: {state.reason}
        </p>
      )}
      {zoomed && state.kind === "drawn" && (
        <DiagramZoomDialog svg={state.svg} width={state.width} onClose={() => setZoomed(false)} />
      )}
    </figure>
  );
});
