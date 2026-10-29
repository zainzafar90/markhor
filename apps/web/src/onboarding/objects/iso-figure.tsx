import { useMemo, type CSSProperties, type ReactElement, type ReactNode } from "react";

import type { ObjectArt } from "./object-rig.ts";
import { parseSvg } from "./svg-markup.ts";
import { SvgNodes } from "./svg-nodes.tsx";

export type Ground = "card" | "window";

export type FigureSize = { w: number; h: number };

/* a group of parsed art; props are the group's own, such as its state marks */
export function ArtGroup(props: {
  markup: string;
  className?: string;
  style?: CSSProperties;
  data?: Record<string, string>;
}): ReactElement {
  const nodes = useMemo(() => parseSvg(props.markup), [props.markup]);

  return (
    <g className={props.className} style={props.style} {...props.data}>
      <SvgNodes nodes={nodes} />
    </g>
  );
}

/* one isometric object: a scaled svg whose colours are theme roles */
export function IsoFigure(props: {
  label: string;
  size: FigureSize;
  ground?: Ground;
  decorative?: boolean;
  className?: string;
  children: ReactNode;
}): ReactElement {
  const { size, ground = "card", decorative = false } = props;
  const names = ["iso-figure", ground === "window" ? "iso-on-window" : "", props.className ?? ""];

  return (
    <div className={names.filter(Boolean).join(" ")} style={{ maxWidth: size.w }}>
      <svg
        className="iso-svg"
        viewBox={`0 0 ${size.w} ${size.h}`}
        role={decorative ? undefined : "img"}
        aria-label={decorative ? undefined : props.label}
        aria-hidden={decorative ? "true" : undefined}
      >
        {props.children}
      </svg>
    </div>
  );
}

/* a figure with one static body */
export function StaticFigure(props: {
  art: ObjectArt;
  size: FigureSize;
  ground?: Ground;
  decorative?: boolean;
  className?: string;
}): ReactElement {
  return (
    <IsoFigure
      label={props.art.label}
      size={props.size}
      ground={props.ground}
      decorative={props.decorative}
      className={props.className}
    >
      <ArtGroup markup={props.art.body} />
    </IsoFigure>
  );
}
