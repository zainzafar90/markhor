import { lazy, memo, Suspense, type ReactElement } from "react";

/* shown until a lazy renderer arrives, and when it cannot draw */
export const RichSourceBlock = memo(function RichSourceBlock(props: {
  kind: "diagram" | "math";
  source: string;
}): ReactElement {
  return (
    <figure className="md-code">
      <pre className="md-code-pre" data-rich={props.kind}>
        <code>{props.source}</code>
      </pre>
    </figure>
  );
});

const MathBlockChunk = lazy(() =>
  import("./rich-math-block.tsx").then((module) => ({ default: module.MathBlock })),
);

const MathInlineChunk = lazy(() =>
  import("./rich-math-block.tsx").then((module) => ({ default: module.MathInline })),
);

/* props are strings, so a reparse of the reply never redraws it */
export const LazyMathBlock = memo(function LazyMathBlock(props: { tex: string }): ReactElement {
  return (
    <Suspense fallback={<RichSourceBlock kind="math" source={props.tex} />}>
      <MathBlockChunk tex={props.tex} />
    </Suspense>
  );
});

export const LazyMathInline = memo(function LazyMathInline(props: {
  tex: string;
  display: boolean;
}): ReactElement {
  return (
    <Suspense fallback={<code className="md-inline-code">{props.tex}</code>}>
      <MathInlineChunk tex={props.tex} display={props.display} />
    </Suspense>
  );
});
