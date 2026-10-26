import { lazy, memo, Suspense, type ReactElement, type RefObject } from "react";

import type { MdBlock } from "./markdown-tree.ts";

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

const DiagramChunk = lazy(() =>
  import("./rich-diagram-block.tsx").then((module) => ({ default: module.DiagramBlock })),
);

const ImageChunks = {
  local: lazy(() =>
    import("./rich-image-view.tsx").then((module) => ({ default: module.LocalImage })),
  ),
  remote: lazy(() =>
    import("./rich-image-view.tsx").then((module) => ({ default: module.RemoteImage })),
  ),
  data: lazy(() =>
    import("./rich-image-view.tsx").then((module) => ({ default: module.DataImage })),
  ),
};

const TableToolsChunk = lazy(() =>
  import("./rich-table-tools.tsx").then((module) => ({ default: module.TableTools })),
);

const FootnoteRefChunk = lazy(() =>
  import("./rich-footnotes-view.tsx").then((module) => ({ default: module.FootnoteRef })),
);

const MathBlockChunk = lazy(() =>
  import("./rich-math-block.tsx").then((module) => ({ default: module.MathBlock })),
);

const MathInlineChunk = lazy(() =>
  import("./rich-math-block.tsx").then((module) => ({ default: module.MathInline })),
);

/* props are strings: reparses never redraw */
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

export const LazyDiagram = memo(function LazyDiagram(props: { source: string }): ReactElement {
  return (
    <Suspense fallback={<RichSourceBlock kind="diagram" source={props.source} />}>
      <DiagramChunk source={props.source} />
    </Suspense>
  );
});

function ImageLabel(props: { alt: string }): ReactElement {
  return <span className="md-image">{`Image: ${props.alt || "untitled"}`}</span>;
}

export const LazyLocalImage = memo(function LazyLocalImage(props: {
  path: string;
  alt: string;
}): ReactElement {
  return (
    <Suspense fallback={<ImageLabel alt={props.alt} />}>
      <ImageChunks.local path={props.path} alt={props.alt} />
    </Suspense>
  );
});

export const LazyRemoteImage = memo(function LazyRemoteImage(props: {
  href: string;
  alt: string;
}): ReactElement {
  return (
    <Suspense fallback={<ImageLabel alt={props.alt} />}>
      <ImageChunks.remote href={props.href} alt={props.alt} />
    </Suspense>
  );
});

export const LazyDataImage = memo(function LazyDataImage(props: {
  href: string;
  alt: string;
}): ReactElement {
  return (
    <Suspense fallback={<ImageLabel alt={props.alt} />}>
      <ImageChunks.data href={props.href} alt={props.alt} />
    </Suspense>
  );
});

export function LazyTableTools(props: {
  block: Extract<MdBlock, { kind: "table" }>;
  wrap: RefObject<HTMLElement | null>;
  fit: boolean;
  onFit(fit: boolean): void;
}): ReactElement {
  return (
    <Suspense fallback={null}>
      <TableToolsChunk {...props} />
    </Suspense>
  );
}

export const LazyFootnoteRef = memo(function LazyFootnoteRef(props: {
  number: number;
}): ReactElement {
  return (
    <Suspense fallback={<sup>{props.number}</sup>}>
      <FootnoteRefChunk number={props.number} />
    </Suspense>
  );
});
