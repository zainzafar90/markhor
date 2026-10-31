import { memo, type ReactElement, type RefObject } from "react";

import type { MdBlock } from "../parse/markdown-tree.ts";
import { guardedLazy } from "./rich-chunk-guard.tsx";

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

export const LazyDiagram = guardedLazy(
  () => import("../diagram/rich-diagram-block.tsx"),
  (module) => module.DiagramBlock,
  (props: { source: string }) => <RichSourceBlock kind="diagram" source={props.source} />,
);

function ImageLabel(props: { alt: string }): ReactElement {
  return <span className="md-image">{`Image: ${props.alt || "untitled"}`}</span>;
}

export const LazyLocalImage = guardedLazy(
  () => import("../blocks/rich-image-view.tsx"),
  (module) => module.LocalImage,
  (props: { path: string; alt: string }) => <ImageLabel alt={props.alt} />,
);

export const LazyRemoteImage = guardedLazy(
  () => import("../blocks/rich-image-view.tsx"),
  (module) => module.RemoteImage,
  (props: { href: string; alt: string }) => <ImageLabel alt={props.alt} />,
);

export const LazyDataImage = guardedLazy(
  () => import("../blocks/rich-image-view.tsx"),
  (module) => module.DataImage,
  (props: { href: string; alt: string }) => <ImageLabel alt={props.alt} />,
);

export const LazyTableTools = guardedLazy(
  () => import("../blocks/rich-table-tools.tsx"),
  (module) => module.TableTools,
  (_props: {
    block: Extract<MdBlock, { kind: "table" }>;
    wrap: RefObject<HTMLElement | null>;
    fit: boolean;
    onFit(fit: boolean): void;
  }) => null,
);

export const LazyFootnoteRef = guardedLazy(
  () => import("./rich-footnotes-view.tsx"),
  (module) => module.FootnoteRef,
  (props: { number: number }) => <sup>{props.number}</sup>,
);

/* props are strings: reparses never redraw */
export const LazyMathBlock = guardedLazy(
  () => import("../math/rich-math-block.tsx"),
  (module) => module.MathBlock,
  (props: { tex: string }) => <RichSourceBlock kind="math" source={props.tex} />,
);

export const LazyMathInline = guardedLazy(
  () => import("../math/rich-math-block.tsx"),
  (module) => module.MathInline,
  (props: { tex: string; display: boolean }) => <code className="md-inline-code">{props.tex}</code>,
);
