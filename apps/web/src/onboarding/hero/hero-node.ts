import { coordinate } from "./iso/iso-projection.ts";
import type { SolidPaths, Vec2 } from "./iso/iso-types.ts";

export type HeroAttrs = Readonly<Record<string, string | number>>;

export type HeroNode = {
  tag: "g" | "path" | "circle" | "ellipse" | "rect" | "text";
  attrs: HeroAttrs;
  children?: readonly HeroNode[];
  text?: string;
};

export type Tone = "hi" | "mid" | "lo" | "faint";

export type Material = "metal" | "dark";

export type SolidStyle = { tone?: Tone; crease?: Tone | "none"; material?: Material };

export function group(attrs: HeroAttrs, children: readonly HeroNode[]): HeroNode {
  return { tag: "g", attrs, children };
}

export function pathNode(d: string, className: string, attrs: HeroAttrs = {}): HeroNode {
  return { tag: "path", attrs: { ...attrs, className, d } };
}

export function lineNode(d: string, tone: Tone = "lo"): HeroNode {
  return pathNode(d, "hero-line", { "data-tone": tone });
}

/* flat tone 0 darkest to 4 lightest */
export function toneNode(d: string, tone: number): HeroNode {
  return pathNode(d, "hero-tone", { "data-t": tone });
}

/* smooth fade between the darkest and lightest tone, 0..7 */
export function rampNode(d: string, level: number): HeroNode {
  return pathNode(d, "hero-ramp", { "data-r": level });
}

export function circleNode(
  at: Vec2,
  r: number,
  className: string,
  attrs: HeroAttrs = {},
): HeroNode {
  return {
    tag: "circle",
    attrs: { ...attrs, className, cx: coordinate(at[0]), cy: coordinate(at[1]), r },
  };
}

export function dotsNode(points: readonly Vec2[], size = 0.5, tone: Tone = "mid"): HeroNode {
  return group(
    { className: "hero-dots", "data-tone": tone },
    points.map((point) => circleNode(point, size, "hero-dot")),
  );
}

export function solidNode(paths: SolidPaths, style: SolidStyle = {}): HeroNode {
  const { tone = "hi", crease = "faint", material = "metal" } = style;
  const kids: HeroNode[] = [pathNode(paths.fill, "hero-fill")];

  paths.shades.forEach((d, shade) => {
    if (d) {
      kids.push(pathNode(d, "hero-shade", { "data-shade": shade }));
    }
  });

  kids.push(pathNode(paths.top, "hero-top"));

  if (crease !== "none") {
    kids.push(lineNode(paths.crease + (paths.bevel ?? ""), crease));
  }

  kids.push(pathNode(paths.outline, "hero-line hero-edge", { "data-tone": tone }));

  return group({ className: "hero-solid", "data-mat": material }, kids);
}

export function silhouetteOf(paths: readonly SolidPaths[]): string[] {
  return paths.map((solid) => solid.fill);
}
