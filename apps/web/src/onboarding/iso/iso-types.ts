export type Vec2 = readonly [number, number];

export type Vec3 = readonly [number, number, number];

export type Projection = {
  origin: Vec2;
  scale: number;
  azimuth: number;
  elevation: number;
};

/* a rounded rectangle on the floor: x, y corner, w by d, corner radius r */
export type Plan = { x: number; y: number; w: number; d: number; r: number };

export type SolidPaths = {
  fill: string;
  outline: string;
  crease: string;
  top: string;
  shades: string[];
  bevel: string | undefined;
};

export type Tone = "hi" | "mid" | "lo" | "faint" | "lit";
