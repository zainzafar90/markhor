import { useId, useMemo, useRef, type CSSProperties, type ReactElement } from "react";

import type { HeroNode } from "./hero-node.ts";
import { HeroNodes } from "./hero-render.tsx";
import { REST_SPEC, type Box } from "./hero-tilt.ts";
import { useHeroLight } from "./use-hero-light.ts";

export type HeroArt = {
  label: string;
  view: Box;
  body: readonly HeroNode[];
  /* path data covering the lit metal */
  silhouette: readonly string[];
  /* parts drawn after the highlight, so it never washes them */
  over?: readonly HeroNode[];
};

const GLINT_W = 70;

export function HeroFigure(props: {
  art: HeroArt;
  className?: string;
  style?: CSSProperties;
}): ReactElement {
  const { art } = props;
  const { view } = art;
  const clip = `hero-${useId().replace(/[^a-zA-Z0-9]/g, "")}`;
  const box = useRef<HTMLDivElement>(null);
  const spec = useRef<SVGCircleElement>(null);
  const glint = useRef<SVGRectElement>(null);
  const targets = useMemo(() => ({ box, spec, glint }), []);

  useHeroLight(targets, view);

  return (
    <div ref={box} className={`hero-figure ${props.className ?? ""}`.trim()} style={props.style}>
      <svg
        className="hero-svg"
        viewBox={`0 0 ${view.w} ${view.h}`}
        role="img"
        aria-label={art.label}
      >
        <defs>
          <clipPath id={clip}>
            {art.silhouette.map((d, index) => (
              <path key={index} d={d} />
            ))}
          </clipPath>
          <radialGradient id={`${clip}-spec`}>
            <stop offset="0" style={{ stopColor: "var(--hero-spec)", stopOpacity: 0.42 }} />
            <stop offset="0.45" style={{ stopColor: "var(--hero-spec)", stopOpacity: 0.1 }} />
            <stop offset="1" style={{ stopColor: "var(--hero-spec)", stopOpacity: 0 }} />
          </radialGradient>
          <linearGradient id={`${clip}-glint`}>
            <stop offset="0" style={{ stopColor: "var(--hero-spec)", stopOpacity: 0 }} />
            <stop offset="0.5" style={{ stopColor: "var(--hero-spec)", stopOpacity: 0.4 }} />
            <stop offset="1" style={{ stopColor: "var(--hero-spec)", stopOpacity: 0 }} />
          </linearGradient>
        </defs>
        <HeroNodes nodes={art.body} />
        <g clipPath={`url(#${clip})`} className="hero-light">
          <circle
            ref={spec}
            cx={REST_SPEC.x * view.w}
            cy={REST_SPEC.y * view.h}
            r={view.w * 0.42}
            fill={`url(#${clip}-spec)`}
            opacity={REST_SPEC.a}
          />
          <rect
            ref={glint}
            x={-GLINT_W / 2}
            y={-view.h * 0.2}
            width={GLINT_W}
            height={view.h * 1.5}
            fill={`url(#${clip}-glint)`}
            opacity="0"
          />
        </g>
        {art.over && <HeroNodes nodes={art.over} />}
      </svg>
    </div>
  );
}
